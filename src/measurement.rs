//* Module is shared between the vehicle computer and the telemetry system */



use std::collections::HashMap;
use std::error::Error;
use std::fs::File;
use std::io::prelude::*; //* Contains the "Read" trait */
use serde::Deserialize;
use toml;
use toml::value::Offset;



//* Public Struct so other files can utilize it */
    //* Pub/Non-Pub members defines who has access (both RW) to it*/
    //* Only functions within the same file has access to non-pub members */
//* Non-public struct is usually utilized as an internal part of a module (parent is public) */

//* Measurement struct is the format send by the simulated device */
pub struct Measurement{
    sensor_id: u8,
    sequence: u64,
    value: i32, //* Scaled integer*/
}  

//* MeasurementTimeStamped struct is the format that the logger used to store data*/
pub struct TimeStampedMeasurement{
    //* name: type */
    time_stamp: u64,           //* us */
    measurement: Measurement, //* Becomes the new owner when we utilize the constructor */
} 

//*! Input: Measurement (senor id, sequence, and raw value)*/
//*! Output: Measurement with sequence and encoded scaled integer based on senor id */

// impl Measurement{
//     //* Constructor. Could go on the stack (usually) or heap depending on the caller*/  
//         //* Both gets dropped automatically regardless of their location */
//         //* Destructor is often not needed since Rust drop them automatically when out of scope */
//     pub fn new(sensor_id: u8, raw_value: f64) -> Self{
//         //* Match with sensor_id -> scaled integer */

//     }


    

//     //* Public functions (getters & setters) */
//     //*! Low-level Side: */


//     //*! Telemetry Side: */

//     //* Private functions */



// }

impl TimeStampedMeasurement{

    //* Constructor for TimeStampedMeasurement */
        //* Passing sensor_measuremenet without ref is required to take ownership */
    pub fn new(time_stamp: u64, sensor_measurement: Measurement) -> Self{
        TimeStampedMeasurement { 
            time_stamp: (time_stamp), 
            measurement: (sensor_measurement) 
        }
    }

}


//*! MetaData used for conversion. Private to measurement.rs */

#[derive(Deserialize)] //* Generates the 'Deserialize' trait for the SensorMetaData DS. Similar to Clone and Copy */
struct SensorMetaData{
    id: u8,
    name: String,
    unit: String,
    scale: f64,
    offset: f64,
}

//* Hashmap 
//* Key: Sensor id
//* Value: SenorMetaData type */
#[derive(Deserialize)]
pub struct SensorRegistry{
    sensors: Vec<SensorMetaData>, 
}
//TODO Define Enum for possible errors
impl SensorRegistry {
    //* Description: Parses toml file and validates each entry
    //* Returns Result<SensorRegistry, Box<dyn Error>>
    //* &str is used here since str has unknown size at compile time. Compiler doesn't know how much space to reserve for each function call */
    //* &str contains {pointer, length} and is 16-byte fixed */
    pub fn parse(path: &str) -> Result<Self, Box<dyn Error>> {
        //TODO validation can be added later
        
        //* Opens the toml file */
        let mut file: File = match File::open(path){
            Err(why) => return Err(Box::new(why)),
            Ok(file) => file,
        };

        let mut s = String::new();
        match file.read_to_string(&mut s) {
            Err(why) => return Err(Box::new(why)), //* If Result is Err type, then  */
            Ok(_) => print!("{path} contains:\n{s}"),
        };
        
        //* Derserialize the String into the vector */
            //* from_str returns Result, and unwrap returns the value from Result if returned Ok */
        let sensor_metadata_vec: SensorRegistry = toml::from_str(&s)?;

        //* This is the same as:    */
        //*  let registry: SensorRegistry = match toml::from_str(&s) {                      */
        //*      Ok(value) => value,                                                        */ 
        //*     Err(why) => return Err(Box::new(why)),                                      */
        //*  };                                                                             */

        return Ok(sensor_metadata_vec)

    }

    //* Description: Used to convert to scaled integer based on the sensor id and value*/
    //* Output: */
    fn encode(&self, sensor_id: u8, sensor_val: f64) -> Result<i32, Box<dyn Error>>{
         //* Check Range */
        if (sensor_id == 0) ||  ( (sensor_id - 1 ) as usize)  >= self.sensors.len() { 
            return Err("Invalid senor_id".into()); //* Into converts type to desired */
                //* Converts to Box<dyn Error>> */
        }
        let sensor_offset: f64 = self.sensors[(sensor_id-1) as usize].offset;
        let sensor_scale: f64 = self.sensors[(sensor_id-1) as usize].scale;

        let scaled_sensor_val: i32 = ((sensor_val * sensor_scale) + sensor_offset) as i32;
        return Ok(scaled_sensor_val);
    }

    //* Description: Used to extract raw sensor value from the scaled integer given the sensor id */
    fn decode(&self, sensor_id: u8, scaled_sensor_val: i32) -> Result<f64, Box<dyn Error>>{
         //* Check Range */
        if (sensor_id == 0) ||  ( (sensor_id - 1 ) as usize)  >= self.sensors.len() { 
            return Err("Invalid senor_id".into()); //* Into converts type to desired */
                //* Converts to Box<dyn Error>> */
        }

        let sensor_offset: f64 = self.sensors[(sensor_id-1) as usize].offset;
        let sensor_scale: f64 = self.sensors[(sensor_id-1) as usize].scale;

        let sensor_val: f64 = ((scaled_sensor_val as f64) - sensor_offset) / sensor_scale;
        return Ok(sensor_val);
    }

    //* Description: Get the Unit of the sensor based on the id */
    fn get_unit(&self, sensor_id: u8) -> Result<&str, Box<dyn Error>>{

        //* Check Range */
        if (sensor_id == 0) ||  ( (sensor_id - 1 ) as usize)  >= self.sensors.len() { 
            return Err("Invalid senor_id".into()); //* Into converts type to desired */
                //* Converts to Box<dyn Error>> */
        }

        return Ok(&self.sensors[(sensor_id-1) as usize].unit)
    }

    //* Description: Get the Name of the sensor based on the id */
    fn get_name(&self, sensor_id: u8) -> Result<&str, Box<dyn Error>>{

       //* Check Range */
        if (sensor_id == 0) ||  ( (sensor_id - 1 ) as usize)  >= self.sensors.len() { 
            return Err("Invalid senor_id".into()); //* Into converts type to desired */
                //* Converts to Box<dyn Error>> */
        }

        return Ok(&self.sensors[(sensor_id-1) as usize].name)
        
    }


}
