use crate::measurement::SensorRegistry;

//*! Mod tells Rust to load this source file */
mod measurement; //* DS and APIs for measurements  */
mod logger;
fn main() {
    println!("Hello, world!");


    //* Parse sensors.toml */
        //* Note: relative path is based off the current working directory (vehicle-telemetry-simulator in our case) */
    SensorRegistry::parse("src/sensors.toml"); //* "src/sensors.toml" is a &'static str type, which is stored at .rodata */



}


