use embassy_net::Stack;
use embassy_time::{Duration, Instant, Timer, with_timeout};
use esp_cat::reconnect::Recovery;
use esp_cat::{info, warn};
use esp_hal::{peripherals::WIFI, rng::Rng};
use esp_println::println;
use esp_radio::wifi::{
    AuthenticationMethodConfig, Config, ConnectionError, ControllerConfig, WifiController,
    WifiError, sta::StationConfig,
};

fn controller(device: WIFI<'_>) -> Result<WifiController<'_>, WifiError> {
    let station = StationConfig::default()
        .with_ssid(env!("WIFI_SSID").try_into().unwrap())
        .with_authentication(AuthenticationMethodConfig::Wpa2Personal(
            include_str!(env!("ESP_CAT_WIFI_FILE")).try_into().unwrap(),
        ));
    WifiController::new(
        device,
        ControllerConfig::default()
            .with_ampdu_rx_enable(false)
            .with_static_rx_buf_num(8)
            .with_rx_ba_win(8)
            .with_rx_queue_size(8)
            .with_dynamic_rx_buf_num(10)
            .with_tx_queue_size(8)
            .with_dynamic_tx_buf_num(8)
            .with_initial_config(Config::Station(station)),
    )
}

fn signal(dbm: i8) {
    if esp_cat::screen::set_wifi_rssi(dbm) {
        crate::visitor::CHANGED.signal(());
    }
}

async fn session(c: &mut WifiController<'_>, stack: Stack<'_>) -> (u64, bool) {
    match with_timeout(Duration::from_secs(20), c.connect_async()).await {
        Ok(Ok(_)) => {}
        Ok(Err(ConnectionError::Failed(_))) => {
            warn!("wifi association failed");
            return (0, false);
        }
        Ok(Err(_)) | Err(_) => {
            warn!("wifi connection stalled");
            return (0, true);
        }
    }
    let associated = Instant::now();
    while !stack.is_link_up() || !stack.is_config_up() {
        if associated.elapsed() >= Duration::from_secs(20) {
            warn!("wifi DHCP timeout");
            return (0, true);
        }
        if with_timeout(Duration::from_secs(1), c.wait_for_disconnect_async())
            .await
            .is_ok()
        {
            return (0, false);
        }
    }
    println!("WiFi OK");
    info!("wifi connected");
    let online = Instant::now();
    let mut misses = 0;
    while stack.is_link_up() && stack.is_config_up() && c.is_connected() {
        if let Some(dbm) = c.rssi().ok().and_then(|v| i8::try_from(v).ok()) {
            misses = 0;
            signal(dbm);
            println!("WiFi RSSI {}", dbm);
        } else {
            misses += 1;
            if misses == 3 {
                warn!("wifi station unresponsive");
                return (online.elapsed().as_secs(), true);
            }
        }
        if with_timeout(Duration::from_secs(10), c.wait_for_disconnect_async())
            .await
            .is_ok()
        {
            break;
        }
    }
    warn!("wifi link or IP lost");
    (online.elapsed().as_secs(), false)
}

#[embassy_executor::task]
pub(crate) async fn connect(mut device: WIFI<'static>, stack: Stack<'static>) {
    let mut policy = Recovery::default();
    loop {
        let mut c = match controller(device.reborrow()) {
            Ok(c) => c,
            Err(_) => {
                let retry = policy.retry(0, true, Rng::new().random());
                warn!("wifi init failed, retry in {} ms", retry.delay_ms);
                Timer::after_millis(retry.delay_ms).await;
                continue;
            }
        };
        loop {
            let (uptime, stalled) = session(&mut c, stack).await;
            signal(i8::MIN);
            let stuck = with_timeout(Duration::from_secs(3), c.disconnect_async())
                .await
                .is_err();
            let retry = policy.retry(uptime, stalled || stuck, Rng::new().random());
            info!("wifi retry in {} ms", retry.delay_ms);
            if retry.restart {
                warn!("wifi restarting driver");
                drop(c);
                Timer::after_millis(retry.delay_ms).await;
                break;
            }
            Timer::after_millis(retry.delay_ms).await;
        }
    }
}
