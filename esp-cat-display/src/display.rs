use crate::notice::Overlay;
use esp_hal::{
    Async,
    delay::Delay,
    gpio::Output,
    spi::master::{
        Address, Command,
        DataMode::{Quad, Single},
        SpiDma,
    },
};

type Pixels = allocator_api2::vec::Vec<u16, esp_alloc::ExternalMemory>;

pub fn frame_buffer() -> Pixels {
    let mut pixels = Pixels::new_in(esp_alloc::ExternalMemory);
    let len = crate::screen::FRAME_BYTES / 2;
    if pixels.try_reserve_exact(len).is_ok() {
        pixels.resize(len, 0);
    }
    esp_println::println!("LCD buffer bytes {}", pixels.len() * 2);
    pixels
}

pub struct Panel {
    pub progress: Option<crate::ota::Progress>,
    pub pixels: Pixels,
    pub pet: &'static mut crate::screen::LivePet,
    pub bus: SpiDma<'static, Async>,
    pub cs: Output<'static>,
    pub light: Output<'static>,
}
pub struct DirtyState {
    pub requested: bool,
    pub patrol_move: u8,
    progress: Option<crate::ota::Progress>,
    prev: Option<crate::screen::ViewState>,
    full: bool,
    overlay: (u32, u8, bool, bool),
}
impl DirtyState {
    pub const fn new() -> Self {
        Self {
            prev: None,
            progress: None,
            overlay: (0, 0, false, false),
            requested: false,
            patrol_move: 0,
            full: false,
        }
    }
    pub const fn full() -> Self {
        Self {
            prev: None,
            progress: None,
            overlay: (0, 0, false, false),
            requested: false,
            patrol_move: 0,
            full: true,
        }
    }
    pub fn invalidate(&mut self) {
        self.prev = None;
    }
    pub fn set_full(&mut self, full: bool) {
        self.full = full;
        if full {
            self.prev = None;
        }
    }
}
impl Default for DirtyState {
    fn default() -> Self {
        Self::new()
    }
}
impl Panel {
    async fn cmd(&mut self, cmd: u32, data: &[u8]) {
        self.cs.set_low();
        self.bus
            .half_duplex_write_async(
                Single,
                Command::_8Bit(2, Single),
                Address::_24Bit(cmd << 8, Single),
                0,
                data,
            )
            .await
            .unwrap();
        self.cs.set_high();
    }
    pub async fn init(&mut self) {
        let delay = Delay::new();
        delay.delay_millis(150);
        self.cmd(0xbb, &[0, 0, 0, 0, 0, 0, 0x5a, 0xa5]).await;
        self.cmd(0xc1, &[0x33]).await;
        self.cmd(0xbb, &[0; 8]).await;
        self.cmd(0x3a, &[0x55]).await;
        self.cmd(0x36, &[0]).await;
        self.cmd(0x11, &[]).await;
        delay.delay_millis(150);
        self.cmd(0x29, &[]).await;
        delay.delay_millis(30);
    }
    fn buffered(&self, view: &crate::screen::ViewState, overlay: &Overlay) -> bool {
        !self.pixels.is_empty()
            && overlay.count == 0
            && overlay.message.is_none()
            && !view.frame.id.is_visitor()
            && view.displayed_room().is_some()
    }

    async fn draw(
        &mut self,
        view: &crate::screen::ViewState,
        dirty: crate::screen::DirtyColumns,
        visitor: Option<(&[u8], crate::state::visitor::Format)>,
        overlay: &Overlay,
        full: bool,
        progress_changed: bool,
    ) -> (usize, u64, u64) {
        let (data, day, frame, widgets) = (&view.data, view.day, view.frame, &view.widgets);
        let mut strip = [0u16; 320 * 6];
        let mut cache = [[usize::MAX; 12]; 6];
        let standard = data.room.is_none() && widgets == &crate::screen::DEFAULT_WIDGET_PROFILE;
        let layout = view.video_layout();
        let buffered = self.buffered(view, overlay) && visitor.is_none();
        let mut fill = 0;
        let mut window = dirty;
        if buffered {
            let t = embassy_time::Instant::now();
            window = self
                .pet
                .update_room(view, dirty, &mut self.pixels, &mut strip[..320], full);
            fill = t.elapsed().as_micros();
        }
        if progress_changed {
            for x in crate::screen::UPDATE_LEFT..474 {
                window.set(x);
            }
        }
        if full && window != crate::screen::DirtyColumns::EMPTY {
            window = crate::screen::DirtyColumns::all();
        }
        let mut active = 0;
        let mut strips = 0;
        if let Some(range) = window.single_window() {
            let start_column = range.start * crate::screen::STRIP_COLUMNS;
            let end_column = range.end * crate::screen::STRIP_COLUMNS - 1;
            self.cmd(0x2a, &crate::screen::window_bytes(0, 319)).await;
            self.cmd(0x2b, &crate::screen::window_bytes(start_column, end_column))
                .await;
            self.cs.set_low();
            let mut cmd = Command::_8Bit(0x32, Single);
            let mut addr = Address::_24Bit(0x2c00, Single);
            for strip_index in range.start..range.end {
                let t = embassy_time::Instant::now();
                if buffered {
                    let start = strip_index * strip.len();
                    let end = start + strip.len();
                    strip.copy_from_slice(&self.pixels[start..end]);
                } else {
                    for (i, col) in strip.chunks_exact_mut(320).enumerate() {
                        let x = strip_index * crate::screen::STRIP_COLUMNS + i;
                        if standard {
                            crate::screen::column(data, day, x, col, &mut cache[i], frame);
                        } else {
                            crate::screen::column_widgets(
                                data,
                                day,
                                x,
                                col,
                                &mut cache[i],
                                frame,
                                widgets,
                            );
                        }
                        self.pet.column(view, x, col, &mut cache[i]);
                        if view.quiet_bell != crate::screen::Bell::Off && x < 12 {
                            view.quiet_bell.column(day, x, col, &mut cache[i]);
                        }
                        if overlay.count > 0 {
                            crate::screen::notice_column(overlay, day, x, col, &mut cache[i]);
                        }
                        if let Some((video, format)) = visitor {
                            layout.column(video, format, x, col, &mut cache[i]);
                        }
                    }
                }
                if let Some(update) = self.progress {
                    let start = strip_index * crate::screen::STRIP_COLUMNS;
                    if start >= crate::screen::UPDATE_LEFT {
                        for (i, col) in strip.chunks_exact_mut(320).enumerate() {
                            crate::screen::update_column(update, start + i, col);
                        }
                    }
                }
                fill += t.elapsed().as_micros();
                let mut transfer = core::pin::pin!(self.bus.half_duplex_write_async(
                    Quad,
                    cmd,
                    addr,
                    0,
                    bytemuck::cast_slice(&strip)
                ));
                core::future::poll_fn(|cx| {
                    let t = embassy_time::Instant::now();
                    let result = transfer.as_mut().poll(cx);
                    active += t.elapsed().as_micros();
                    result
                })
                .await
                .unwrap();
                cmd = Command::None;
                addr = Address::None;
                strips += 1;
            }
            self.cs.set_high();
        }
        self.light.set_high();
        (strips, fill, active)
    }
    pub async fn show(&mut self, data: &crate::state::Data, day: bool, frame: crate::pet::Frame) {
        self.show_widgets(data, day, frame, &crate::screen::DEFAULT_WIDGET_PROFILE)
            .await;
    }
    pub async fn show_widgets(
        &mut self,
        data: &crate::state::Data,
        day: bool,
        frame: crate::pet::Frame,
        widgets: &crate::screen::WidgetProfile,
    ) {
        let now = embassy_time::Instant::now();
        let (_, fill, active) = self
            .draw(
                &crate::screen::ViewState::with_widgets(*data, day, frame, *widgets),
                crate::screen::DirtyColumns::all(),
                None,
                &Overlay::EMPTY,
                true,
                false,
            )
            .await;
        if frame.index != 0 {
            return;
        }
        esp_println::println!(
            "LCD day {} us {} active {} fill {} free {}",
            day,
            now.elapsed().as_micros(),
            active + fill,
            fill,
            esp_alloc::HEAP.free_caps(esp_alloc::MemoryCapability::Internal.into())
        );
    }
    pub async fn show_partial(
        &mut self,
        state: &mut DirtyState,
        data: &crate::state::Data,
        day: bool,
        frame: crate::pet::Frame,
    ) {
        self.show_partial_widgets(
            state,
            data,
            day,
            frame,
            &crate::screen::DEFAULT_WIDGET_PROFILE,
        )
        .await;
    }
    pub async fn show_partial_widgets(
        &mut self,
        state: &mut DirtyState,
        data: &crate::state::Data,
        day: bool,
        frame: crate::pet::Frame,
        widgets: &crate::screen::WidgetProfile,
    ) {
        let view = crate::screen::ViewState::with_widgets(*data, day, frame, *widgets);
        self.show_dashboard(state, &view, None, &Overlay::EMPTY, None)
            .await;
    }
    pub async fn show_dashboard(
        &mut self,
        state: &mut DirtyState,
        view: &crate::screen::ViewState,
        visitor: Option<(&[u8], crate::state::visitor::Format, bool)>,
        overlay: &Overlay,
        composition: Option<&crate::animation::Composition>,
    ) -> bool {
        let now = embassy_time::Instant::now();
        let mut next = *view;
        let stamp = (
            overlay.id,
            overlay.count,
            overlay.message.is_some(),
            overlay.message.is_some_and(|m| m.turning),
        );
        if state.overlay != stamp {
            state.overlay = stamp;
            state.invalidate();
        }
        if overlay.message.is_some() {
            next.data.signals &= !crate::pet::Context::VACUUM;
            next.frame = crate::pet::Id::ReactWave.rest();
            next.data.room = None;
            next.data.accessories = [0; 3];
        }
        let refresh = visitor.is_none_or(|(_, _, pending)| pending);
        let visitor = visitor.and_then(|(frame, format, _)| {
            next.visitor(Some(frame)).map(|pixels| (pixels, format))
        });

        if !next.data.active
            && visitor.is_none()
            && next.displayed_room().is_some_and(|room| room.animated())
        {
            next.data.weather_tick = (now.as_millis() / 200) as u8;
        }
        let bonus = next.frame.id.spec().mode == crate::pet::Mode::Bonus;
        if state
            .prev
            .as_ref()
            .is_some_and(|prev| (prev.frame.id.spec().mode == crate::pet::Mode::Bonus) != bonus)
        {
            esp_println::println!("LCD bonus {} minimum {}", bonus, next.data.bonus_seconds);
        }
        let buffered = self.buffered(&next, overlay) && visitor.is_none();
        let mut dirty = match state.prev.as_ref() {
            Some(prev) if buffered && !self.buffered(prev, overlay) => {
                crate::screen::DirtyColumns::all()
            }
            Some(prev) => crate::screen::DirtyColumns::dashboard(
                prev,
                &next,
                state.full && !buffered,
                refresh,
            ),
            None => crate::screen::DirtyColumns::all(),
        };
        let progress_changed = state.progress != self.progress;
        state.progress = self.progress;
        let composed = self.pet.prepare_at(
            &next,
            composition.filter(|_| overlay.message.is_none()),
            &mut dirty,
            now.as_millis(),
        );
        if !progress_changed && dirty == crate::screen::DirtyColumns::EMPTY {
            #[cfg(feature = "debug-api")]
            crate::debug::record_skipped_redraw();
            state.prev = Some(next);
            self.light.set_high();
            return false;
        }
        let partial = cfg!(feature = "experimental-room-windows")
            && buffered
            && !progress_changed
            && self.progress.is_none()
            && state
                .prev
                .as_ref()
                .is_some_and(|prev| self.buffered(prev, overlay) && next.stable_room(prev));
        let draw_start = embassy_time::Instant::now();
        let (strips, fill, active) = self
            .draw(
                &next,
                dirty,
                visitor,
                overlay,
                state.full && !partial,
                progress_changed,
            )
            .await;
        if strips == 0 {
            #[cfg(feature = "debug-api")]
            crate::debug::record_skipped_redraw();
            state.prev = Some(next);
            return false;
        }
        let draw_us = draw_start.elapsed().as_micros();
        let plan_us = draw_start.duration_since(now).as_micros();
        let wait_us = draw_us.saturating_sub(active + fill);
        crate::screen::activity::observe(
            &next,
            composition,
            self.pet.visible_gear(),
            state.requested,
            state.patrol_move,
            overlay.message.is_some(),
        );
        #[cfg(feature = "debug-api")]
        crate::debug::record_render(
            (plan_us + draw_us).min(u32::MAX as u64) as u32,
            strips,
            plan_us as u32,
            fill as u32,
            wait_us as u32,
        );
        let visible =
            strips > 0
                && (composed
                    || (composition.is_none()
                        && overlay.message.is_none()
                        && visitor.is_none()
                        && !next.frame.id.is_visitor()
                        && next.widgets.slots.iter().any(|slot| {
                            slot.enabled && slot.kind == crate::screen::WidgetKind::Pet
                        })));
        if strips > 0
            && overlay.message.is_none()
            && visitor.is_none()
            && next.displayed_room().is_some()
            && !next.data.active
            && let Some(info) = next.data.idle.as_ref()
            && matches!(info.kind, b'E' | b'T' | b'H' | b'S' | b'N')
            && state.prev.as_ref().and_then(|v| v.data.idle) != next.data.idle
        {
            esp_println::println!(
                "LCD {} {} {} level {}",
                match info.kind {
                    b'T' => "trend",
                    b'H' => "office",
                    b'S' | b'N' => "daylight",
                    _ => "solar",
                },
                core::str::from_utf8(&info.main)
                    .unwrap_or_default()
                    .trim_end_matches('\0'),
                core::str::from_utf8(&info.detail)
                    .unwrap_or_default()
                    .trim_end_matches('\0'),
                info.level
            );
        }
        let room = next.displayed_room();
        if room
            != state
                .prev
                .as_ref()
                .and_then(crate::screen::ViewState::displayed_room)
        {
            if let Some(scene) = room {
                crate::info!(
                    "LCD {} phase={} weather={} strips={}",
                    match scene.theme {
                        crate::state::Theme::City => "Berlin",
                        crate::state::Theme::Mountains => "Mountains",
                        crate::state::Theme::Office => "Office",
                        crate::state::Theme::Retreat => "Retreat",
                        crate::state::Theme::Sign => "Sign",
                    },
                    scene.phase,
                    char::from(scene.weather as u8),
                    strips
                );
            } else {
                crate::info!("LCD classic");
            }
        }
        state.prev = Some(next);
        if visitor.is_some() && !cfg!(feature = "debug-api")
            || visitor.is_none() && next.frame.index != 0
        {
            return visible;
        }
        esp_println::println!(
            "LCD partial day {} us {} active {} fill {} strips {} bytes {} plan {} wait {} free {}",
            next.day,
            plan_us + draw_us,
            active + fill,
            fill,
            strips,
            strips * crate::screen::STRIP_BYTES,
            plan_us,
            wait_us,
            esp_alloc::HEAP.free_caps(esp_alloc::MemoryCapability::Internal.into())
        );
        visible
    }
}
