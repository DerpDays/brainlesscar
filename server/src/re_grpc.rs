use std::net::SocketAddr;

use re_grpc_server::MessageProxy;
use re_sdk::MemoryLimit;
use re_smart_channel::Receiver;

pub async fn serve_from_channel(
    addr: SocketAddr,
    memory_limit: MemoryLimit,
    channel_rx: Receiver<re_log_types::LogMsg>,
) {
    let message_proxy = MessageProxy::new(memory_limit);
    let event_tx = message_proxy.event_tx.clone();

    tokio::spawn(async move {
        use re_smart_channel::SmartMessagePayload;

        loop {
            let msg = match channel_rx.try_recv() {
                Ok(msg) => match msg.payload {
                    SmartMessagePayload::Msg(msg) => msg,
                    SmartMessagePayload::Flush { on_flush_done } => {
                        on_flush_done(); // we don't buffer
                        continue;
                    }
                    SmartMessagePayload::Quit(err) => {
                        if let Some(err) = err {
                            tracing::debug!("smart channel sender quit: {err}");
                        } else {
                            tracing::debug!("smart channel sender quit");
                        }
                        break;
                    }
                },
                Err(re_smart_channel::TryRecvError::Disconnected) => {
                    tracing::debug!("smart channel sender closed, closing receiver");
                    break;
                }
                Err(re_smart_channel::TryRecvError::Empty) => {
                    // Let other tokio tasks run:
                    tokio::task::yield_now().await;
                    continue;
                }
            };

            let msg = match re_log_encoding::protobuf_conversions::log_msg_to_proto(
                msg,
                re_log_encoding::Compression::LZ4,
            ) {
                Ok(msg) => msg,
                Err(err) => {
                    tracing::error!("failed to encode message: {err}");
                    continue;
                }
            };

            if event_tx.send(Event::Message(msg)).await.is_err() {
                tracing::debug!("shut down, closing sender");
                break;
            }
        }
    });

    // if let Err(err) = serve_impl(addr, message_proxy, shutdown).await {
    //     re_log::error!("message proxy server crashed: {err}");
    // }
}
