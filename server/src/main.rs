use std::io::pipe;

#[tokio::main]
async fn main() -> std::io::Result<()> {
    // Initialise "named pipe"
    let mut b_s = match std::fs::File::create_new("/dev/shm/ln") {
        Ok(f) => f,
        Err(err) => {
            return Err(err)
        }
    };
    
    Ok(())
}
