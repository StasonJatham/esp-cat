#![no_std]
#![no_main]

use embassy_executor::Spawner;
use embassy_futures::select::{Either5, select5};
use embassy_net::StackResources;
use embassy_time::{Duration, Instant, with_timeout};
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
fn debug_show(
    now: u64,
    view: &Data,
    engine: &pet::Engine,
    start: Instant,
    event_start: Option<Instant>,
) {
    let us = start.elapsed().as_micros().min(u32::MAX as u64) as u32;
    let event_us = event_start.map(|s| s.elapsed().as_micros().min(u32::MAX as u64) as u32);
    debug::record_render(us, event_us, true);
    debug_sync(now, view, engine);
}

async fn show_view(
    lcd: &mut display::Panel,
    dirty: &mut display::DirtyState,
    view: &Data,
    invert: bool,
    engine: &pet::Engine,
) {
    let frame = engine.frame;
    let mut view = *view;
    view.accessories = engine.accessories(Instant::now().as_millis());
    let mut panel = esp_cat::screen::ViewState::dashboard(view, view.day ^ invert, frame);
    if view.active || !view.online {
        visitor::stop();
    }
    let mut slot = visitor::SLOT.lock().await;
    let now = Instant::now().as_millis();
    if !view.online || view.active || slot.watch_until <= now {
        slot.watch_until = 0;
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
        lcd.show_dashboard(dirty, &panel, None).await;
    } else {
        lcd.show_dashboard(dirty, &panel, Some((&slot.pixels, slot.format)))
            .await;
        visitor::PRESENTED.signal(());
    }
}

#[esp_hal::main]
async fn main(spawner: Spawner) -> ! {
    let p = esp_hal::init(esp_hal::Config::default().with_cpu_clock(CpuClock::max()));
    esp_alloc::heap_allocator!(size: 60 * 1024);
    let psram = esp_hal::psram::Psram::new(p.PSRAM, Default::default());
    if psram.size() > 0 {
        esp_alloc::psram_allocator!(&psram);
    }
    info!("boot: esp-cat");
    esp_rtos::start(TimerGroup::new(p.TIMG0).timer0);
    let mut lcd = display::Panel {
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
    #[cfg(feature = "debug-api")]
    let boot_show = Instant::now();
    show_view(&mut lcd, &mut dirty, &view, invert, &engine).await;
    #[cfg(feature = "debug-api")]
    {
        debug_sync(Instant::now().as_millis(), &view, &engine);
        debug_show(Instant::now().as_millis(), &view, &engine, boot_show, None);
    }
    let mut touch = esp_hal::i2c::master::I2c::new(
        p.I2C0,
        esp_hal::i2c::master::Config::default().with_frequency(Rate::from_khz(400)),
    )
    .unwrap()
    .with_sda(p.GPIO4)
    .with_scl(p.GPIO8);
    let mut irq = Input::new(p.GPIO11, InputConfig::default().with_pull(Pull::Up));
    let read = |bus: &mut esp_hal::i2c::master::I2c<'_, esp_hal::Blocking>| {
        let mut b = [0u8; 8];
        bus.write(0x3bu8, &[0xb5, 0xab, 0xa5, 0x5a, 0, 0, 0, 8, 0, 0, 0])?;
        bus.read(0x3bu8, &mut b)?;
        Ok::<_, esp_hal::i2c::master::Error>(b)
    };
    let touch_ok = read(&mut touch).is_ok();
    println!("LCD touch {}", touch_ok);
    println!("LCD ready");
    info!("lcd ready touch={}", touch_ok);
    static RES: StaticCell<StackResources<4>> = StaticCell::new();
    let (stack, runner) = embassy_net::new(
        Interface::station(),
        embassy_net::Config::dhcpv4(Default::default()),
        RES.init(StackResources::new()),
        Rng::new().random() as u64,
    );
    spawner.spawn(net::wifi::connect(p.WIFI, stack).unwrap());
    spawner.spawn(net::runner(runner).unwrap());
    spawner.spawn(net::receive(stack).unwrap());
    spawner.spawn(visitor::pull(stack).unwrap());
    let mut clock_at = Instant::now().as_millis();
    let mut meeting_timer = state::Timer::default();
    let mut last_tap = Instant::now();
    let mut last_clip = engine.frame.id;
    loop {
        let event = select5(
            net::UPDATES.wait(),
            net::REACTIONS.wait(),
            net::V2_REQUESTS.wait(),
            irq.wait_for_falling_edge(),
            visitor::CHANGED.wait(),
        );
        let now = Instant::now().as_millis();
        let mut wait = engine.due.saturating_sub(now);
        if view.epoch_ms != 0 {
            wait = wait.min(1000u64.saturating_sub(now.saturating_sub(clock_at)));
        }
        if let Ok(slot) = visitor::SLOT.try_lock() {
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
                #[cfg(feature = "debug-api")]
                let show_start = Instant::now();
                show_view(&mut lcd, &mut dirty, &view, invert, &engine).await;
                #[cfg(feature = "debug-api")]
                debug_show(now, &view, &engine, show_start, None);
                continue;
            }
        };
        match result {
            Either5::Fifth(()) => {
                show_view(&mut lcd, &mut dirty, &view, invert, &engine).await;
            }
            Either5::First(mut next) => {
                if !next.online {
                    next.widgets = view.widgets;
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
                    #[cfg(feature = "debug-api")]
                    let show_start = Instant::now();
                    show_view(&mut lcd, &mut dirty, &view, invert, &engine).await;
                    #[cfg(feature = "debug-api")]
                    debug_show(now, &view, &engine, show_start, Some(event_start));
                } else {
                    #[cfg(feature = "debug-api")]
                    {
                        debug::record_skipped_redraw();
                        debug_sync(now, &view, &engine);
                    }
                }
            }
            Either5::Second(reaction) => {
                #[cfg(feature = "debug-api")]
                let event_start = Instant::now();
                let now = Instant::now().as_millis();
                if engine.react(reaction, now) {
                    #[cfg(feature = "debug-api")]
                    {
                        debug::reaction_accepted();
                        debug::reaction_played();
                    }
                    if engine.frame.id != last_clip {
                        last_clip = engine.frame.id;
                        debug!("pet clip {}", last_clip.name());
                    }
                    #[cfg(feature = "debug-api")]
                    let show_start = Instant::now();
                    show_view(&mut lcd, &mut dirty, &view, invert, &engine).await;
                    #[cfg(feature = "debug-api")]
                    debug_show(now, &view, &engine, show_start, Some(event_start));
                } else {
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
                let outcome = engine.react_v2(request.state, now);
                match outcome {
                    animation::V2Outcome::Accepted => {
                        #[cfg(feature = "debug-api")]
                        debug::reaction_accepted();
                        if engine.frame.id != last_clip {
                            last_clip = engine.frame.id;
                            debug!("pet clip {}", last_clip.name());
                        }
                        #[cfg(feature = "debug-api")]
                        let show_start = Instant::now();
                        show_view(&mut lcd, &mut dirty, &view, invert, &engine).await;
                        #[cfg(feature = "debug-api")]
                        {
                            debug::reaction_played();
                            debug_show(now, &view, &engine, show_start, Some(event_start));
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
                        let _ = reason;
                        #[cfg(feature = "debug-api")]
                        {
                            debug::reaction_rejected(reason);
                            debug_sync(now, &view, &engine);
                        }
                    }
                }
                net::ack_v2(net::V2Ack {
                    id: request.id,
                    outcome,
                });
            }
            Either5::Fourth(()) => {
                #[cfg(feature = "debug-api")]
                let event_start = Instant::now();
                if let Ok(b) = read(&mut touch) {
                    if b[0] != 0 || b[1] == 0 || last_tap.elapsed().as_millis() < 150 {
                        continue;
                    }
                    let axis = |a: u8, b: u8| u16::from_be_bytes([a & 15, b]);
                    if state::theme_tap(axis(b[2], b[3]), axis(b[4], b[5])) {
                        last_tap = Instant::now();
                        invert = !invert;
                        info!("theme invert={}", invert);
                        #[cfg(feature = "debug-api")]
                        let show_start = Instant::now();
                        show_view(&mut lcd, &mut dirty, &view, invert, &engine).await;
                        #[cfg(feature = "debug-api")]
                        debug_show(
                            Instant::now().as_millis(),
                            &view,
                            &engine,
                            show_start,
                            Some(event_start),
                        );
                    } else {
                        let now = Instant::now().as_millis();
                        if engine.touch(view.context(), now) {
                            last_tap = Instant::now();
                            debug!("pet touch");
                            #[cfg(feature = "debug-api")]
                            let show_start = Instant::now();
                            show_view(&mut lcd, &mut dirty, &view, invert, &engine).await;
                            #[cfg(feature = "debug-api")]
                            debug_show(now, &view, &engine, show_start, Some(event_start));
                        }
                    }
                }
            }
        }
    }
}
