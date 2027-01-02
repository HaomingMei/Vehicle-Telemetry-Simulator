//! The Logger Module provides the logic and makes logging stateful. */
//! Support Goals: Manual Flush, Automatic Flush (timed?), Triggered-basedFlush,
//!                Sync Log -> Async Log later, Extract
 
use std::fs::File;
use std::error::Error;
use std::thread;
use std::time::Duration;

use std::sync::Mutex;

use std::path::Path;
use crate::measurement::TimeStampedMeasurement;

const BUFFER_ENTRIES: usize = 100; 
const FLUSH_THRESHOLD: u8 = 80; //* 80%  */
const LOGGER_THR_INTERVAL: u64 = 100; //* Runs then sleeps for 10ms */
//* Approach 1: std lib BufWrite (Automatic buffer management & flush implemented) */
//* Approach 2: Self-managed Writebuffer (Manual buffer managementand and flush) */

//* Choosing Approach 2 rn for learning purposes */
pub struct Logger{
    file: File,


    write_buf: Mutex<Vec<TimeStampedMeasurement>>, //* Vector w/ BUFFER_ENTRIES number of TimeStampedMeasurement entries  */
        //* Stored on thread stack, adding onto the constructor caller */
}   

impl Logger{
    //* Constructor associating file with a Logger and allocates a write buffer*/
    //TODO TEST: Invalid path should be rejected
    pub fn new(path: &str) -> Result<Self, Box<dyn Error>>{

        //* Validate that file extension is "csv" type */
        let curr_path = Path::new(path);
        
        if curr_path.extension() != Some("csv".as_ref()){ //* as_ref converts &str ("csv") to a &OsStr to match left side */
            //* &OsStr doesn't implement the From trait, so into doesn't work here */
            //* Because the .into() {B} method has a blanket implementation that looks up whether B supports the From trait and tries to use that  */
            //* &OsStr doesn't support the From trait so it deosn't work. as_ref is a unidirection borrowing conversion */

            return Err("Expected a .csv file".into()); //* Converts &str into Box<dyn Error> type
        }

        let file: File = File::create(path)?;

        let write_buf = Mutex::new(Vec::<TimeStampedMeasurement>::with_capacity(BUFFER_ENTRIES));
        //* Creates file if missing. If already exist, the content is wiped */
            //* mut is not needed since no place needs to a mutable ref*/

        Ok( Self{ 
            file, 
            write_buf,
        } )
    }

    //* Description: Writer thread queues data to the write buffer. Flushes triggers automatically if above threshold */
        //* log must be an exclusive borrow */
    //* Note: Program ensures one exclusive thread writer to this file but can't restrict other program from writing to it */
 
    pub fn log_thr_fn(log: &mut Logger){
        //* If File still exist and valid */
        //* If write_buf exceeded threshold then flush */

        thread::sleep(Duration::from_millis(LOGGER_THR_INTERVAL));
    }

    //* Description: Pushes a TimeStampedMeasurement onto the write buffer
    //* Management Thread passes a non mutable ref to the TimeStampledMeasurement  */

    pub fn logger_push(new_entry: &TimeStampedMeasurement){
        Self.write_buffer.
    }
    // //* Description: Helper Flush function  */
    // fn flush()


    // //* Description: Extracts all content from the File and returns pointer to heap allocated buffer */
    // fn extract() 



}
pub enum LoggerState{
   idle,
   writing,
}

