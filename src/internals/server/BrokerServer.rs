use tokio::net::{TcpListener, TcpStream};
use tokio::sync::Semaphore;
use std::sync::Arc;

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
async fn handle_connection(stream: TcpStream) {
    todo!()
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
2. cancellation with select! and CancelationToken
3. Task tracking with TaskTracker
 */

/* remaining things to implement
1. failure detection or silent client using CancellationToken
2. graceful shutdown on crtl + c and connection draining using TaskTracker
*/