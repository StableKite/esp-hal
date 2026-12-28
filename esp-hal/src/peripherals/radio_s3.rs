// Only the shared radio blocks use the C3 register layout. In particular,
// interrupts, SAR control and the analog read selector belong to the S3 PAC.
use esp32s3::radio as pac;

create_peripheral!(#[doc = "RF I2C masters."] WIFI_I2C <= I2C_ANA_MST());
create_peripheral!(#[doc = "Wi-Fi clear channel assessment."] WIFI_BB <= BB());
create_peripheral!(#[doc = "Wi-Fi baseband enable."] WIFI_CLK <= APB_CTRL());
create_peripheral!(#[doc = "Wi-Fi receiver setup."] WIFI_NRX <= NRX());
create_peripheral!(#[doc = "Wi-Fi baseband configuration."] WIFI_AGC <= AGC());
create_peripheral!(#[doc = "Wi-Fi MAC queue registers."] WIFI_SLOTS <= WIFI());
create_peripheral!(#[doc = "Wi-Fi front end gates."] WIFI_FE <= FE());
create_peripheral!(#[doc = "Bluetooth LE link controller."] BLE_LINK <= BT());
create_peripheral!(#[doc = "Bluetooth LE baseband."] BLE_BB <= BTBB());
