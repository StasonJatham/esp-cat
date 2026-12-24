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

pub struct Panel {
    pub bus: SpiDma<'static, Async>,
    pub cs: Output<'static>,
    pub light: Output<'static>,
}
pub struct DirtyState {
    prev: Option<crate::screen::ViewState>,
    full: bool,
}
impl DirtyState {
    pub const fn new() -> Self {
        Self {
            prev: None,
            full: false,
        }
    }
    pub const fn full() -> Self {
        Self {
            prev: None,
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
    async fn draw(
        &mut self,
        data: &crate::state::Data,
        day: bool,
        frame: crate::pet::Frame,
        dirty: crate::screen::DirtyColumns,
        widgets: &crate::screen::WidgetProfile,
        visitor: Option<(&[u8], crate::state::visitor::Format)>,
    ) -> (usize, u64, u64) {
        let mut strip = [0u16; 320 * 6];
        let mut cache = [[usize::MAX; 12]; 6];
        let standard = widgets == &crate::screen::DEFAULT_WIDGET_PROFILE;
        let mut fill = 0;
        let mut active = 0;
        let mut strips = 0;
        for range in dirty.strip_ranges() {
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
                    if let Some((video, format)) = visitor {
                        crate::screen::video_column(video, format, x, col, &mut cache[i]);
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
                data,
                day,
                frame,
                crate::screen::DirtyColumns::all(),
                widgets,
                None,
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
        self.show_dashboard(state, &view, None).await;
    }
    pub async fn show_dashboard(
        &mut self,
        state: &mut DirtyState,
        view: &crate::screen::ViewState,
        visitor: Option<(&[u8], crate::state::visitor::Format)>,
    ) {
        let now = embassy_time::Instant::now();
        let mut next = *view;
        let visitor = visitor
            .and_then(|(frame, format)| next.visitor(Some(frame)).map(|pixels| (pixels, format)));
        let day = next.day;
        let bonus = next.frame.id.spec().mode == crate::pet::Mode::Bonus;
        if state
            .prev
            .as_ref()
            .is_some_and(|prev| (prev.frame.id.spec().mode == crate::pet::Mode::Bonus) != bonus)
        {
            esp_println::println!("LCD bonus {} minimum {}", bonus, next.data.bonus_seconds);
        }
        let dirty = match state.prev.as_ref() {
            Some(prev) => crate::screen::DirtyColumns::dashboard(prev, &next, state.full),
            None => crate::screen::DirtyColumns::all(),
        };
        if dirty == crate::screen::DirtyColumns::EMPTY {
            state.prev = Some(next);
            self.light.set_high();
            return;
        }
        let (strips, fill, active) = self
            .draw(&next.data, day, next.frame, dirty, &next.widgets, visitor)
            .await;
        state.prev = Some(next);
        if visitor.is_some() && !cfg!(feature = "debug-api")
            || visitor.is_none() && next.frame.index != 0
        {
            return;
        }
        esp_println::println!(
            "LCD partial day {} us {} active {} fill {} strips {} bytes {} free {}",
            day,
            now.elapsed().as_micros(),
            active + fill,
            fill,
            strips,
            strips * crate::screen::STRIP_BYTES,
            esp_alloc::HEAP.free_caps(esp_alloc::MemoryCapability::Internal.into())
        );
    }
}
