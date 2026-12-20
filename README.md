# MMO Server simulation
This repo simulates a real MMO backend server, handling hundreds of connections at the same time.
The point of this repo is to research different optimization tenchines used in real
production systems, since MMO servers tend to be a high .

---

## Overview
This system has been developed to be as performant as possible using 
the [Axum](https://docs.rs/axum/latest/axum/) crate and tokio runtime 
in Rust.

TODO: describe system and architecture

### Optimizations

TODO: describe optimizations used in the codebase

### Benchmarking
Every major optimization is benchmarked against its previous version.

TODO: each benchmark is displayed here

---

> This repo has been part of my research on backend systems and extremly 
> performant systems using Rust. 
> Final conclusions on [my website](https://borrasnil.com/wip)
