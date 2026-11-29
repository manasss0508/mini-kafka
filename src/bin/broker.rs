use mini_kafka::internals::{
    server::{BrokerServer::BrokerServer}
};


#[tokio::main]
async fn main() {
    // creating broker server
    let server = BrokerServer::init("127.0.0.1:8080".to_owned());

    // starting server
    server.serve().await;
}

