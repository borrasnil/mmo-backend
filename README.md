# MMO Server simulation
This repo simulates a real MMO backend server, handling hundreds of connections at the same time.
The point of this repo is to research different optimization tenchines used in real
production systems. Since MMO servers tend to be a high user frequency its the
perfect target to test performance on.

---

## Overview
This system has been developed to be as performant as possible using 
the [Axum](https://docs.rs/axum/latest/axum/) crate and tokio runtime 
in Rust.

The work is split into two parts, a RESTful API handling auth and 
general work and a UDP connection for real time connection that
works on a 20 tick per second loop.

### API v1

```
POST    /auth/register
POST    /auth/login
POST    /auth/logout

GET     /worlds
GET     /worlds/{id}/status
POST    /worlds/{id}/join

GET     /friends
DELETE  /friends      
GET     /friends/requests
POST    /friends/requests
DELETE  /friends/requests

GET     /msg
GET     /msg/{player_id}
POST    /msg/{player_id}

GET     /leaderboards
GET     /leaderboards/{lb}
```

### UDP world-server

- **Server messages**
```
PlayerWelcome
PlayerKick

WorldSnapshot

EntitySpawn
EntityDespawn
EntityDied

ContainerOpen
ContainerClose
ContainerChange
```

- **Client messages**
```
WorldJoin
WorldDisconnect

Move
ActiveSlot
EquipItem

EntityInteract
EntityAttack

ContainerClick
```

### Optimizations

TODO: describe optimizations used in the codebase

### Benchmarking
Every major optimization is benchmarked against its previous version.

TODO: each benchmark is displayed here

---

> This repo has been part of my research on performant backend systems.
> Final conclusions on [my website](https://borrasnil.com/WIP)
