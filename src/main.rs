mod message;
mod ticket;
mod chat;
mod cli;
mod input;

use std::{str::FromStr, thread};
use anyhow::Result;
use clap::Parser;
use iroh::{protocol::Router, Endpoint, NodeId, Watcher};
use iroh_gossip::{
    net::Gossip,
    proto::TopicId,
};
use crate::message::{Message, MessageBody};
use crate::ticket::{Ticket};
use crate::cli::{Command};
use rand::distributions::{Alphanumeric, DistString};

/// Chat over iroh-gossip
///
/// This broadcasts unsigned messages over iroh-gossip.
#[tokio::main]
async fn main() -> Result<()> {
    let args = cli::Args::parse();

    let endpoint = Endpoint::builder().discovery_n0().bind().await?;

    let gossip = Gossip::builder().spawn(endpoint.clone());

    let router = Router::builder(endpoint.clone())
        .accept(iroh_gossip::ALPN, gossip.clone())
        .spawn();

    let current_name: String = match args.name {
        Some(name) => name,
        None => Alphanumeric.sample_string(&mut rand::thread_rng(), 16).to_string()
    };

    println!("> our node id: {}", endpoint.node_id());

    // parse the cli command
    let (topic, node) = match &args.command {
        Command::Open => {
            let topic = TopicId::from_bytes(rand::random());
            println!("> opening chat room for topic {topic}");
            let ticket = Ticket {
                topic,
                node: Some(endpoint.node_addr().initialized().await)
            };
            println!("> ticket to join us: {ticket}");
            println!("> waiting for nodes to join us...");
            (topic, None)
        }
        Command::Join { ticket } => {
            let Ticket { topic, node } = Ticket::from_str(ticket)?;
            println!("> joining chat room for topic {topic}");
            println!("> trying to connect to the node...");
            endpoint.add_node_addr(node.clone().unwrap())?;
            (topic, node)
        }
    };

    let node_ids: Vec<NodeId> = node.into_iter().map(|addr| addr.node_id).collect();
    let (sender, receiver) = gossip.subscribe_and_join(topic, node_ids).await?.split();
    println!("> connected!");

    // subscribe and print loop
    tokio::spawn(chat::subscribe_loop(
        receiver,
        sender.clone(),
        endpoint.node_id(),
        current_name.clone()
    ));

    match args.command {
        Command::Join { ticket: _ } => {
            let message = Message::new(MessageBody::AboutMe {
                from: endpoint.node_id(),
                name: current_name,
            });
            sender.broadcast(message.to_vec().into()).await?;
        }
        _ => {}
    }

    // spawn an input thread that reads stdin
    // create a multi-provider, single-consumer channel
    let (line_tx, mut line_rx) = tokio::sync::mpsc::channel(1);
    // and pass the `sender` portion to the `input_loop`
    thread::spawn(move || input::input_loop(line_tx));

    // broadcast each line we type
    println!("> type a message and hit enter to broadcast...");
    // listen for lines that we have typed to be sent from `stdin`
    while let Some(text) = line_rx.recv().await {
        // create a message from the text
        let message = Message::new(MessageBody::Message {
            from: endpoint.node_id(),
            text: text.clone(),
        });
        // broadcast the encoded message
        sender.broadcast(message.to_vec().into()).await?;
        println!("> sent: {text}");
    }
    router.shutdown().await?;

    Ok(())
}