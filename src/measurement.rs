//* Module is shared between the vehicle computer and the telemetry system */


//* Public Struct so other files can utilize it */
    //* Pub/Non-Pub members defines who has access (both RW) to it*/
    //* Only functions within the same file has access to non-pub members */
//* Non-public struct is usually utilized as an internal part of a module (parent is public) */
pub struct Measurement{
    sensor_id: u8,
    sequence: u64,
    value: i32, //* Scaled integer*/
} 

//*! Input: Sensor ID and raw value*/
//*! Output: Measurement with sequence and encoded scaled integer based on senor id */

//* */
impl Measurement{
    //* Constructor. Could go on the stack (usually) or heap depending on the caller*/  
        //* Both gets dropped automatically regardless of their location */
        //* Destructor is often not needed since Rust drop them automatically when out of scope */
    pub fn new() -> Self{

    }

    

    //* Public functions (getters & setters) */


    //* Private functions */
}
