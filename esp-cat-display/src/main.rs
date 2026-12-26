#![no_std]
#![no_main]

use embassy_executor::Spawner;
use embassy_futures::select::{Either5, select5};
use embassy_net::StackResources;
use embassy_time::{Duration, Instant, with_timeout};
use esp_cat::notice::Contact;
use esp_cat::state::Data;
use esp_cat::{animation, debug, display, info, pet, state};
use esp_hal::{
    clock::CpuClock,
    gpio::{Input, InputConfig, Level, Output, OutputConfig, Pull},
    rng::Rng,
    spi::master::{Config, Spi},
    time::Rate,
    timer::timg::TimerGroup,
};
use esp_println::println;
use esp_radio::wifi::Interface;
use static_cell::StaticCell;

mod net;
mod visitor;

esp_bootloader_esp_idf::esp_app_desc!();
#[panic_handler]
fn panic(info: &core::panic::PanicInfo) -> ! {
    println!("panic: {}", info);
    esp_hal::system::software_reset()
}

#[cfg(feature = "debug-api")]
fn debug_sync(now: u64, view: &Data, engine: &pet::Engine) {
    debug::record_tick(now);
    let mode = if view.active {
        debug::MODE_MEETING
    } else if !view.online {
        debug::MODE_OFFLINE
    } else {
        match view.mood {
            state::Mood::Door => debug::MODE_DOOR,
            state::Mood::Guard => debug::MODE_GUARD,
            state::Mood::Cold => debug::MODE_COLD,
            _ => debug::MODE_NORMAL,
        }
    };
    debug::record_mode(mode);
    let (anim, tracks, reaction) = if let Some(active) = engine.v2 {
        (Some(active.animation), active.state.track_count, 2)
    } else if engine.reaction.is_some() {
        (None, 0, 1)
    } else {
        (None, 0, 0)
    };
    debug::record_animation(anim, tracks, reaction);
    debug::record_clip(engine.frame.id as u8, engine.frame.index);
}

#[cfg(feature = "debug-api")]
fn debug_show(now: u64, view: &Data, engine: &pet::Engine, event_start: Instant) {
    debug::record_event(event_start.elapsed().as_micros().min(u32::MAX as u64) as u32);
    debug_sync(now, view, engine);
}

async fn show_view(
    lcd: &mut display::Panel,
    dirty: &mut display::DirtyState,
    view: &Data,
    invert: bool,
    engine: &mut pet::Engine,
) -> bool {
    dirty.patrol_move = engine.patrol_move;
    dirty.requested = engine.reaction.is_some() || engine.v2.is_some();
    lcd.progress = net::ota::PROGRESS.lock(|p| *p);
    let frame = engine.frame;
    let mut view = *view;
    if engine.v2.is_none() {
        view.accessories = engine.accessories(Instant::now().as_millis());
    }
    let mut panel = esp_cat::screen::ViewState::dashboard(view, view.day ^ invert, frame);
    if view.active || !view.online {
        visitor::stop();
    }
    let mut slot = visitor::SLOT.lock().await;
    let now = Instant::now().as_millis();
    if !view.online || slot.quiet_until <= now {
        slot.quiet_until = 0;
    }
    panel.quiet_bell = esp_cat::screen::Bell::at(slot.quiet_until.saturating_sub(now)).0;
    if !view.online || view.active || slot.watch_until <= now {
        slot.watch_until = 0;
    }
    if !view.online || view.active || slot.bell_until <= now {
        slot.bell_until = 0;
    } else if panel.watch_door() {
        panel.frame.id = pet::Id::Doorbell;
        panel.frame.index = (((10_000 - (slot.bell_until - now)) / 160) % 4) as u8;
    }
    if !view.online || view.active || slot.until <= now {
        if slot.watch_until > now {
            panel.watch_door();
        }
        if slot.until != 0 {
            if view.active || !view.online {
                slot.pixels.fill(0);
            }
            slot.until = 0;
        }
        drop(slot);
        let blocked = view.active || !view.online || panel.frame.id.is_visitor();
        let overlay = net::PRESENTATION.lock(|q| q.borrow_mut().update(now, blocked));
        let composition = if blocked || overlay.message.is_some() {
            None
        } else {
            engine.display_composition(now)
        };
        let visible = lcd
            .show_dashboard(dirty, &panel, None, &overlay, composition.as_ref())
            .await
            && !blocked
            && (engine.v2.is_none() || composition.is_some());
        let shown = !blocked
            && overlay.message.is_none()
            && lcd.progress.is_none()
            && panel.displayed_room().is_none_or(|room| room.warning == 0)
            && panel
                .widgets
                .slots
                .iter()
                .any(|slot| slot.enabled && slot.kind == esp_cat::screen::WidgetKind::Pet);
        let meal = lcd.pet.visible_meal();
        if let Some(credit) = engine.presented(Instant::now().as_millis(), shown, meal) {
            let counter = match credit {
                pet::EffectCredit::Meal => &net::MEALS,
                pet::EffectCredit::Nap => &net::NAPS,
            };
            counter.fetch_add(1, core::sync::atomic::Ordering::Relaxed);
        }
        visible
    } else {
        let overlay = net::PRESENTATION.lock(|q| q.borrow_mut().update(now, true));
        lcd.show_dashboard(
            dirty,
            &panel,
            Some((&slot.pixels, slot.format, slot.pending)),
            &overlay,
            None,
        )
        .await;
        engine.presented(now, false, None);
        slot.pending = false;
        visitor::PRESENTED.signal(());
        false
    }
}

#[esp_hal::main]
async fn main(spawner: Spawner) -> ! {
    let p = esp_hal::init(esp_hal::Config::default().with_cpu_clock(CpuClock::max()));
    let ota = net::ota::Device::new(p.FLASH, p.RTC_TIMER);
    esp_alloc::heap_allocator!(size: 60 * 1024);
    let psram = esp_hal::psram::Psram::new(p.PSRAM, Default::default());
    if psram.size() > 0 {
        esp_alloc::psram_allocator!(&psram);
    }
    info!("boot: esp-cat");
    esp_rtos::start(TimerGroup::new(p.TIMG0).timer0);
    static PET: static_cell::ConstStaticCell<esp_cat::screen::LivePet> =
        static_cell::ConstStaticCell::new(esp_cat::screen::LivePet::EMPTY);
    let mut lcd = display::Panel {
        pet: PET.take(),
        progress: None,
        pixels: display::frame_buffer(),
        bus: Spi::new(
            p.SPI2,
            Config::default()
                .with_frequency(Rate::from_mhz(40))
                .with_min_async_transfer_size(64),
        )
        .unwrap()
        .with_sck(p.GPIO47)
        .with_sio0(p.GPIO21)
        .with_sio1(p.GPIO48)
        .with_sio2(p.GPIO40)
        .with_sio3(p.GPIO39)
        .with_dma(p.DMA_CH0)
        .into_async(),
        cs: Output::new(p.GPIO45, Level::High, OutputConfig::default()),
        light: Output::new(p.GPIO1, Level::Low, OutputConfig::default()),
    };
    lcd.init().await;
    let mut view = Data::OFF;
    let mut invert = false;
    let mut dirty = display::DirtyState::full();
    let mut engine = pet::Engine::new(view.context(), Instant::now().as_millis());
    show_view(&mut lcd, &mut dirty, &view, invert, &mut engine).await;
    #[cfg(feature = "debug-api")]
    debug_sync(Instant::now().as_millis(), &view, &engine);
    let touch = esp_hal::i2c::master::I2c::new(
        p.I2C0,
        esp_hal::i2c::master::Config::default().with_frequency(Rate::from_khz(400)),
    )
    .unwrap()
    .with_sda(p.GPIO4)
    .with_scl(p.GPIO8);
    let irq = Input::new(p.GPIO11, InputConfig::default().with_pull(Pull::Up));
    spawner.spawn(touch_input(touch, irq).unwrap());
    println!("LCD ready");
    info!("lcd ready");
    static RES: StaticCell<StackResources<4>> = StaticCell::new();
    let (stack, runner) = embassy_net::new(
        Interface::station(),
        embassy_net::Config::dhcpv4(Default::default()),
        RES.init(StackResources::new()),
        Rng::new().random() as u64,
    );
    spawner.spawn(net::wifi::connect(p.WIFI, stack).unwrap());
    spawner.spawn(net::runner(runner).unwrap());
    spawner.spawn(net::receive(stack, ota).unwrap());
    spawner.spawn(visitor::pull(stack).unwrap());
    let mut clock_at = Instant::now().as_millis();
    let mut meeting_timer = state::Timer::default();
    let mut last_tap = Instant::now();
    let mut gestures = esp_cat::screen::Gestures::default();
    let mut last_clip = engine.frame.id;
    let mut observed = None;
    loop {
        let showing = net::PRESENTATION.lock(|q| q.borrow().showing());
        if showing || view.active || !view.online || lcd.progress.is_some() {
            gestures.cancel();
        }
        let event = select5(
            net::UPDATES.wait(),
            net::REACTIONS.wait(),
            net::V2_REQUESTS.wait(),
            TOUCH.receive(),
            visitor::CHANGED.wait(),
        );
        let now = Instant::now().as_millis();
        let mut wait = engine
            .due
            .saturating_sub(now)
            .min(net::PRESENTATION.lock(|q| q.borrow().wait_ms(now)));
        if !showing && !view.active && view.room.is_some_and(|room| room.animated()) {
            wait = wait.min(200 - now % 200);
        }
        if !showing && esp_cat::environment::enabled(&view) {
            let step = esp_cat::environment::STEP_MS;
            wait = wait.min(step - now % step);
        }
        if engine.v2.is_some() && !showing {
            wait = wait.min(100);
        }
        if view.epoch_ms != 0 {
            wait = wait.min(1000u64.saturating_sub(now.saturating_sub(clock_at)));
        }
        if let Ok(slot) = visitor::SLOT.try_lock() {
            if slot.bell_until > now {
                wait = wait.min(160);
            }
            wait = wait.min(esp_cat::screen::Bell::at(slot.quiet_until.saturating_sub(now)).1);
            for expiry in [slot.until, slot.watch_until] {
                if expiry != 0 {
                    wait = wait.min(expiry.saturating_sub(now));
                }
            }
        }
        if view.active {
            wait = wait.min(meeting_timer.next_frame_ms(now));
        }
        let result = match with_timeout(Duration::from_millis(wait.max(1)), event).await {
            Ok(v) => v,
            Err(_) => {
                let now = Instant::now().as_millis();
                let elapsed = now.saturating_sub(clock_at) / 1000;
                clock_at += elapsed * 1000;
                view.advance_seconds(elapsed);
                engine.advance(view.context(), now, Rng::new().random());
                if view.active {
                    meeting_timer.tick(&mut view, now);
                }
                if engine.frame.id != last_clip {
                    last_clip = engine.frame.id;
                    debug!("pet clip {}", last_clip.name());
                }
                let visible = show_view(&mut lcd, &mut dirty, &view, invert, &mut engine).await;
                let scene = engine.scene_seed();
                if scene != observed {
                    observed = None;
                    if visible && scene.is_some() {
                        #[cfg(feature = "debug-api")]
                        debug!(
                            "idle {} seed {}",
                            engine.frame.id.name(),
                            scene.unwrap_or_default()
                        );
                        observed = scene;
                    }
                }
                #[cfg(feature = "debug-api")]
                debug_sync(now, &view, &engine);
                continue;
            }
        };
        match result {
            Either5::Fifth(()) => {
                engine.alert_guard(Instant::now().as_millis());
                show_view(&mut lcd, &mut dirty, &view, invert, &mut engine).await;
            }
            Either5::First(mut next) => {
                if !next.online {
                    next.widgets = view.widgets;
                    next.room = view.room;
                    next.day = view.day;
                    next.active = view.active;
                    next.elapsed = view.elapsed;
                }
                #[cfg(feature = "debug-api")]
                let event_start = Instant::now();
                let now = Instant::now().as_millis();
                if view.epoch_ms != next.epoch_ms || !view.online {
                    clock_at = now;
                }
                if view.holiday_mode != next.holiday_mode {
                    info!("holiday mode={}", next.holiday_mode);
                }
                if view.online != next.online {
                    info!("panel link online={}", next.online);
                }
                if view.active != next.active {
                    info!("meeting active={}", next.active);
                }
                if view.mood != next.mood {
                    debug!("mood {:?}", next.mood);
                }
                let old_frame = engine.frame;
                engine.set_bonus_seconds(next.bonus_seconds);
                engine.set_needs(next.needs);
                engine.set_theme(next.room.map(|room| room.theme));
                engine.sync(next.context(), now);
                if engine.frame.id != last_clip {
                    last_clip = engine.frame.id;
                    debug!("pet clip {}", last_clip.name());
                }
                meeting_timer.sync(&mut next, now);
                if next.day != view.day {
                    invert = false;
                }
                let redraw = view != next || engine.frame != old_frame;
                view = next;
                if redraw {
                    show_view(&mut lcd, &mut dirty, &view, invert, &mut engine).await;
                    #[cfg(feature = "debug-api")]
                    debug_show(now, &view, &engine, event_start);
                } else {
                    #[cfg(feature = "debug-api")]
                    {
                        debug::record_skipped_redraw();
                        debug_sync(now, &view, &engine);
                    }
                }
                net::ota::displayed(view.online, view.active);
            }
            Either5::Second(reaction) => {
                #[cfg(feature = "debug-api")]
                let event_start = Instant::now();
                let now = Instant::now().as_millis();
                if engine.react(reaction, now) {
                    #[cfg(feature = "debug-api")]
                    {
                        debug::reaction_accepted();
                    }
                    if engine.frame.id != last_clip {
                        last_clip = engine.frame.id;
                        debug!("pet clip {}", last_clip.name());
                    }
                    let _visible =
                        show_view(&mut lcd, &mut dirty, &view, invert, &mut engine).await;
                    #[cfg(feature = "debug-api")]
                    {
                        if _visible {
                            debug::reaction_played();
                        }
                        debug_show(now, &view, &engine, event_start);
                    }
                } else {
                    esp_cat::screen::activity::reject(animation::V2Reason::Priority);
                    #[cfg(feature = "debug-api")]
                    {
                        debug::reaction_rejected(animation::V2Reason::Priority);
                        debug_sync(now, &view, &engine);
                    }
                }
            }
            Either5::Third(request) => {
                #[cfg(feature = "debug-api")]
                let event_start = Instant::now();
                let now = Instant::now().as_millis();
                let id = request.id;
                let mut outcome = request.dispatch(&mut engine, now);
                match outcome {
                    animation::V2Outcome::Accepted | animation::V2Outcome::Played => {
                        #[cfg(feature = "debug-api")]
                        debug::reaction_accepted();
                        if engine.frame.id != last_clip {
                            last_clip = engine.frame.id;
                            debug!("pet clip {}", last_clip.name());
                        }
                        if show_view(&mut lcd, &mut dirty, &view, invert, &mut engine).await {
                            outcome = animation::V2Outcome::Played;
                        }
                        #[cfg(feature = "debug-api")]
                        {
                            if outcome.played() {
                                debug::reaction_played();
                            }
                            debug_show(now, &view, &engine, event_start);
                        }
                    }
                    animation::V2Outcome::NoReaction => {
                        #[cfg(feature = "debug-api")]
                        {
                            debug::reaction_rejected(animation::V2Reason::NoReaction);
                            debug_sync(now, &view, &engine);
                        }
                    }
                    animation::V2Outcome::Rejected(reason) => {
                        esp_cat::screen::activity::reject(reason);
                        #[cfg(feature = "debug-api")]
                        {
                            debug::reaction_rejected(reason);
                            debug_sync(now, &view, &engine);
                        }
                    }
                }
                net::ack_v2(net::V2Ack { id, outcome });
            }
            Either5::Fourth((input, captured)) => {
                #[cfg(feature = "debug-api")]
                let event_start = Instant::now();
                if captured.elapsed().as_millis() > 200 {
                    gestures.cancel();
                    continue;
                }
                if let Contact::Down(x, y) = input {
                    if net::PRESENTATION.lock(|q| q.borrow_mut().tap(x, y)) {
                        println!(
                            "LCD notice tap {} {} queue {}",
                            y,
                            319 - x,
                            captured.elapsed().as_millis()
                        );
                        gestures.cancel();
                        last_tap = Instant::now();
                        show_view(&mut lcd, &mut dirty, &view, invert, &mut engine).await;
                        continue;
                    }
                    if last_tap.elapsed().as_millis() < 150 {
                        continue;
                    }
                }
                let now = Instant::now().as_millis();
                if lcd.progress.is_some()
                    || net::PRESENTATION.lock(|q| q.borrow().showing())
                    || !visitor::SLOT.try_lock().is_ok_and(|s| {
                        s.until <= now && s.watch_until <= now && s.bell_until <= now
                    })
                {
                    gestures.cancel();
                    continue;
                }
                if let Contact::Down(x, y) = input {
                    if (view.speech.is_some() || view.idle.is_some_and(|v| v.kind == b'Z'))
                        && let Some(turn) =
                            esp_cat::screen::ViewState::dashboard(view, view.day, engine.frame)
                                .page_turn(input)
                    {
                        net::PAGE_TURNS[turn as usize]
                            .fetch_add(1, core::sync::atomic::Ordering::Relaxed);
                        gestures.cancel();
                        last_tap = Instant::now();
                        continue;
                    }
                    if state::theme_tap(x, y) {
                        gestures.cancel();
                        last_tap = Instant::now();
                        invert = !invert;
                        info!("theme invert={}", invert);
                        show_view(&mut lcd, &mut dirty, &view, invert, &mut engine).await;
                        #[cfg(feature = "debug-api")]
                        debug_show(Instant::now().as_millis(), &view, &engine, event_start);
                        continue;
                    }
                }
                if let Some(response) = gestures.sample(input, &view, &engine, now)
                    && engine.respond(view.context(), now, response)
                {
                    last_tap = Instant::now();
                    debug!("pet touch");
                    if show_view(&mut lcd, &mut dirty, &view, invert, &mut engine).await {
                        net::TAPS.fetch_add(1, core::sync::atomic::Ordering::Relaxed);
                    }
                    #[cfg(feature = "debug-api")]
                    debug_show(now, &view, &engine, event_start);
                }
            }
        }
    }
}

static TOUCH: embassy_sync::channel::Channel<
    embassy_sync::blocking_mutex::raw::CriticalSectionRawMutex,
    (Contact, Instant),
    4,
> = embassy_sync::channel::Channel::new();

#[embassy_executor::task]
async fn touch_input(
    mut touch: esp_hal::i2c::master::I2c<'static, esp_hal::Blocking>,
    mut irq: Input<'static>,
) {
    let read = |bus: &mut esp_hal::i2c::master::I2c<'_, esp_hal::Blocking>| {
        let mut b = [0u8; 8];
        bus.write(0x3bu8, &[0xb5, 0xab, 0xa5, 0x5a, 0, 0, 0, 8, 0, 0, 0])?;
        bus.read(0x3bu8, &mut b)?;
        Ok::<_, esp_hal::i2c::master::Error>(b)
    };

    println!("LCD touch {}", read(&mut touch).is_ok());
    let mut contact = esp_cat::notice::Touch::default();
    loop {
        let held = contact.needs_poll();
        let poll = net::PRESENTATION.lock(|q| q.borrow().poll_interval(held));
        let delay = Duration::from_millis(poll.unwrap_or(80));
        if with_timeout(delay, irq.wait_for_falling_edge())
            .await
            .is_err()
            && poll.is_none()
        {
            continue;
        }
        let captured = Instant::now();
        let input = match read(&mut touch) {
            Ok(data) => contact.sample(data),
            Err(_) => {
                if !held {
                    continue;
                }
                contact = esp_cat::notice::Touch::default();
                Contact::Cancel
            }
        };
        if held || matches!(input, Contact::Down(..)) {
            TOUCH.send((input, captured)).await;
        }
    }
}
