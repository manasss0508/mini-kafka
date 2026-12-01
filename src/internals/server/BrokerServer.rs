use tokio::net::{TcpListener, TcpStream};
use tokio::sync::Semaphore;
use std::sync::Arc;
use tokio::io::AsyncReadExt;
use tokio::time::{timeout, Duration};
// represent broker
pub struct BrokerServer {
    addr : String,
}
impl BrokerServer {
    pub fn init(addr: String) -> Self {
        Self {
            addr,
        }
    }

    pub async fn serve(&self) {

        // creating tcp listner
        let mut listener = TcpListener::bind(&self.addr)
        .await
        .expect("failed to start tcp listner");

        // creating semaphore with 500 permits, for admission control
        // 500 concurrent connections
        let semaphore = Arc::new(Semaphore::new(500));


        // getting connections 
        loop {
            // 1. taking permit
            let permit = semaphore.clone()
                .acquire_owned()
                .await
                .unwrap();

            // 2. then accepting connection
            let (stream, _) = listener.accept().await.unwrap();

            // handle the connection concurrently and isolating fault
            tokio::spawn(async move {
                // 3. giving permit to this task
                let _permit = permit;

                // proccessing the stream
                handle_connection(stream).await;

                // now when task will end permit will be returned to semaphore
            });
        }

    }
}
async fn handle_connection(mut stream: TcpStream) {
    // creating buffer to store data
    let mut buffer = [0u8;1024];

    // read stream and if data is not available wait for 30s then terminate client
    let results = timeout(
        Duration::from_secs(30),
        stream.read(&mut buffer),
    ).await
        .map_err(|_|{ // if got Err that means time has elpased so we need to terminate
            return;
        }).unwrap()
        .map_err(|e|{
            println!(" error occured while reading stream : {:?}",e);
            return;
        }).unwrap();

    // if read is sucessfull
    if results == 0 { // client was disconnected
        println!("client has disconnected");
        return
    }else {
        // we got the data, now we can process
        println!("{:?}",buffer);
        return
    }
    
}


/* thoery concept ----
1. fault isolation
2. admission control
3. failure detection by timeout
4. nagle's algorithm
5. gracefull shutdown - draining
*/ 

/* implementation concept ----
1. RAII with semaphore - admission control
2. slilent client termination using tokio::time::timeout
2. cancellation with select! and CancelationToken
3. Task tracking with TaskTracker
 */

/* remaining things to implement
1. failure detection or silent client using CancellationToken
2. graceful shutdown on crtl + c and connection draining using TaskTracker
*/