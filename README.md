# P2P Chat over Iroh Gossip

This is a simple **peer-to-peer chat application** built on top of [Iroh](https://github.com/n0-computer/iroh) and its gossip protocol.  
It allows multiple peers to communicate directly without any central server, exchanging text messages in real time.

---

## ✨ Features
- Peer-to-peer messaging over `iroh-gossip`.
- Open a chat room and share a **ticket** to let others join.
- Broadcast text messages to all connected peers.
- Works on a **single computer** with multiple terminals (perfect for testing).

---

## 🚀 Usage

### 1. Start a new chat room
In the first terminal:
```bash
cargo run -- --name user1 open
```

### 2. Join existing chat room
In the second terminal:
```bash
cargo run -- --name user2 join <ticket>
```