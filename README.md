# Joke Teller Pro — Moringa AI Capstone

**Prompt-Powered Kickstart: Building a Beginner's Toolkit for Rust + Iced GUI**

A desktop application built as the Moringa AI Capstone project. It demonstrates Rust fundamentals, the Iced GUI framework, and live API integration by fetching random dad jokes from [icanhazdadjoke.com](https://icanhazdadjoke.com/).

**Author:** Fawcett Simiyu  
**Course:** Moringa AI Capstone Project  
**Date:** 2026

---

## Support the Project

💰 **Support the Project**

If you find this project valuable, please consider supporting its continued development.

[![Donate via Paystack](https://img.shields.io/badge/Donate-Paystack-00BFFF?style=for-the-badge&logo=paystack&logoColor=white)](https://paystack.shop/pay/fawcettdonations)

**Contact:**

- **WhatsApp:** [+254794689731](https://wa.me/254794689731)
- **LinkedIn:** [fawcetteugene](https://www.linkedin.com/in/fawcetteugene/)

---

## Overview

Joke Teller Pro is a cross-platform Rust desktop app with a modern dark-themed GUI. Click a button to fetch a random dad joke over the network, with loading states, error handling, and a running joke counter. The project serves as a practical introduction to Rust, async HTTP with `reqwest`, JSON parsing with `serde`, and building UIs with Iced.

---

## Features

- **Beautiful GUI** with a modern dark theme (Iced 0.10)
- **Random dad jokes** fetched from a live REST API
- **Loading states** with visual feedback while requests are in flight
- **Joke counter** tracking how many jokes you've fetched
- **Error handling** with friendly, user-facing messages
- **Responsive window** — resizable 600×500 default layout

---

## Tech Stack

| Layer | Technology |
|-------|------------|
| Language | Rust (2021 edition) |
| GUI framework | [Iced](https://github.com/iced-rs/iced) 0.10 |
| HTTP client | [reqwest](https://github.com/seanmonstar/reqwest) 0.11 |
| Serialization | [serde](https://serde.rs/) 1.0 |
| Joke API | [icanhazdadjoke.com](https://icanhazdadjoke.com/) |

---

## Prerequisites

- **Rust** 1.70 or later — install via [rustup.rs](https://rustup.rs/)
- An internet connection (required for fetching jokes)

---

## Installation & Running

```bash
# Clone the repository
git clone https://github.com/<your-username>/MoringaCapstoneProject.git
cd MoringaCapstoneProject

# Build and run (first build may take 2–3 minutes)
cargo run
```

### Release build

```bash
cargo build --release
./target/release/moringa_ai_capstone_fawcett
```

---

## Project Structure

```
MoringaCapstoneProject/
├── Cargo.toml          # Package manifest and dependencies
├── Cargo.lock          # Locked dependency versions
├── src/
│   └── main.rs         # Application entry point and UI logic
├── README.md
└── CapstoneProject_FawcettSimiyu.pdf   # Capstone documentation
```

---

## How It Works

1. The app launches a dark-themed Iced window titled **Joke Teller Pro**.
2. Clicking **Tell Me a Joke!** triggers an async `GET` request to the dad joke API.
3. While waiting, a loading message is shown and the button is disabled.
4. On success, the joke text is displayed and the counter increments.
5. On failure (network or API error), a friendly error message is shown.

---

## Acknowledgments

- [Iced](https://github.com/iced-rs/iced) — cross-platform GUI library for Rust
- [icanhazdadjoke.com](https://icanhazdadjoke.com/) — free dad joke API
- Moringa School — AI Capstone program
