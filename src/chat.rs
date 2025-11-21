use std::collections::HashMap;
use std::time::{SystemTime, UNIX_EPOCH};

use anyhow::Result;
use futures_lite::StreamExt;
use iroh::NodeId;
use iroh_gossip::api::{Event, GossipReceiver, GossipSender};

use crate::message::{Message, MessageBody};

/// Handle incoming events
pub async fn subscribe_loop(
    mut receiver: GossipReceiver,
    sender: GossipSender,
    current_from: NodeId,
    current_name: String,
) -> Result<()> {
    let mut names = HashMap::new();

    while let Some(event) = receiver.try_next().await? {
        if let Event::Received(msg) = event {
            match Message::from_bytes(&msg.content)?.body {
                MessageBody::AboutMe { from, name } => {
                    names.insert(from, name.clone());
                    println!("> {} is now known as {}", from.fmt_short(), name);

                    sender
                        .broadcast(make_ping_message(current_from, current_name.clone()).to_vec().into())
                        .await?;
                    println!("> just sent ping");
                }
                MessageBody::Message { from, text } => {
                    let name = names
                        .get(&from)
                        .map_or_else(|| from.fmt_short(), String::to_string);
                    println!("{}: {}", name, text);
                }
                MessageBody::Ping { from, name, .. } => {
                    names.insert(from, name.clone());
                    println!("> {} is now known as {}", from.fmt_short(), name);
                }
            }
        }
    }
    Ok(())
}

/// Generate Ping-message
pub fn make_ping_message(node_id: NodeId, name: String) -> Message {
    let time = SystemTime::now()
        .duration_since(UNIX_EPOCH)
        .unwrap()
        .as_millis();
    Message::new(MessageBody::Ping { from: node_id, name, time })
}
