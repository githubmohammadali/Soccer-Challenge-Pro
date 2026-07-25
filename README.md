# Soccer Challenge Pro ⚽

A professional penalty shootout simulation game developed in **Rust** using the **Macroquad** game framework.

## Overview

Soccer Challenge Pro is an arcade-style penalty shootout game that combines precision aiming, dynamic difficulty, goalkeeper AI, obstacles, power-ups, and progression mechanics to create an engaging gameplay experience.

The project was developed as a university programming project with a focus on software design, game state management, collision detection, and Rust programming concepts.

---

## Features

### Gameplay

* Mouse-based aiming system
* Adjustable shot power
* Progressive difficulty levels
* Goalkeeper AI with adaptive behavior
* Static and moving obstacles
* Combo and score multiplier system
* Lives system
* Tutorial mode for new players

### Power-Ups

* Extra Life
* Freeze Keeper
* Golden Ball bonus mechanic

### Visual Effects

* Particle explosion effects
* Camera shake feedback
* Goal and collision animations

### Game States

* Main Menu
* Tutorial
* Playing
* Pause Menu
* Game Over

### Persistence

* High score saving using JSON files
* Automatic loading of previous records

---

## Technologies Used

### Language

* Rust

### Libraries

* Macroquad
* Rand
* Serde
* Serde JSON

---

## Project Structure

```text
src/
├── main.rs       # Rendering and game loop
├── game.rs       # Core gameplay logic
├── types.rs      # Data structures, traits and save system
└── effects.rs    # Particle effects and camera shake
```

---

## Rust Concepts Demonstrated

* Structs and Enums
* Traits
* Ownership and Borrowing
* Pattern Matching
* Module System
* State Management
* Collision Detection
* File Handling
* Serialization and Deserialization

---

## How to Run

### Clone Repository

```bash
git clone <repository-url>
cd soccer-challenge-pro
```

### Build and Run

```bash
cargo run
```

### Build Release Version

```bash
cargo build --release
```

---

## Controls

| Action        | Control                   |
| ------------- | ------------------------- |
| Aim Shot      | Mouse                     |
| Charge Power  | Hold Left Mouse Button    |
| Shoot         | Release Left Mouse Button |
| Pause Game    | ESC                       |
| Continue      | C or ESC                  |
| Restart Match | R                         |
| Tutorial      | T                         |
| Start Game    | ENTER                     |

---

## Gameplay Progression

### Level 1

* Basic goalkeeper movement

### Level 2

* Static obstacle introduced
* Score multiplier enabled

### Level 3

* Moving obstacle
* Improved goalkeeper AI
* Increased difficulty

---

## Save System

The game automatically stores the highest score in:

```text
save.json
```

The file is loaded when the game starts and updated whenever a new high score is achieved.

---

## Educational Objectives

This project demonstrates:

* Interactive game development in Rust
* Event-driven programming
* Game loop architecture
* Object collision handling
* Basic artificial intelligence techniques
* Modular software design
* Persistent data storage

---

## Author

University Programming Project

Developed using Rust and Macroquad.
