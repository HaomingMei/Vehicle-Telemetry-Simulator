//! The Logger Module provides the logic and makes logging stateful. */
//! Support Goals: Manual Flush, Automatic Flush (timed?), Triggered-basedFlush,
//!                Sync Log -> Async Log later, Extract
 
const BUFFER_ENTRIES: usize = 100; 
const FLUSH_THRESHOLD: u8 = 80; //* 80%  */
//* Approach 1: std lib BufWrite (Automatic buffer management & flush implemented) */
//* Approach 2: Self-managed Writebuffer (Manual buffer managementand and flush) */

//* Choosing Approach 2 rn for learning purposes */
pub struct Logger{
    file: File,
    write_buf: [TimeStampedMeasurement; BUFFER_ENTRIES], //* Array w/ BUFFER_ENTRIES number of TimeStampedMeasurement entries  */
    len: usize,
}

impl Logger{
    //* Constructor associating file with a Logger and its write buffer*/
    pub fn new

    //* Description: Writer thread queues data to the write buffer. Flushes triggers automatically if above threshold */
    pub fn log()


    //* Description: Helper Flush function  */
    fn flush()


    //* Description: Extracts all content from the File and returns pointer to heap allocated buffer */
    fn extract() 



}
pub enum LoggerState{
   idle,
   writing,
}

