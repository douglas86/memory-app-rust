# Memories CRUD Application

---

# [Introduction](#table-of-content)

## Motivation for this project

This app was originally developed to give me the skills needed to write a full stack Rust application. It is very useful
for saving your travel photos like when you go on trips somewhere in the world.

## Why this stack?

This application uses the full Rust stack from the frontend to the backend and even the database. Rust was used to offer
extreme performance and security as we take safety and security very seriously in today's day and age.

Iced was used to provide a clean and responsive user interface. Transferring data to the Axum server using zero copy
framework which is significantly lower overhead than JSON. Surreal DB was used as a multimodel database to offer greater
security at the lower level by defining security process on the database schema. Integration
tests have also been introduced in the Axum server when posting data to database to make sure that all data is kept
clean while new features are built out.

## Features so far:

- Create memories via a form to store in the database
- Serializes and deserializes data between iced and Axum using rkyv crate for zero copy framework
- Significantly lower overhead than JSON
- Using a multimodel database for storing
- Integration tests are all passing on the Server

---

# Table of Content

- [Introduction](#introduction)
- [How I set up this project with Iced, Axum and Surreal DB](#how-i-set-up-this-project-with-iced-axum-and-surreal-db)
- [Getting Started](#getting-started)

---

## [How I set up this project with Iced, Axum and Surreal DB](#table-of-content)

1. [Setting up the Workspace](#setting-up-the-workspace)
2. [Setting up iced](#setting-up-iced-1)
3. [Setting up Axum](#setting-up-axum-1)
4. [Setting up Surreal DB](#setting-up-surreal-db-1)

### [Setting up the Workspace](#how-i-set-up-this-project-with-iced-axum-and-surreal-db)

What is a Workspace?

A workspace is a set of packages that share the same Cargo.lock and output directory. A workspace consists of two types
of creates that are stored in the workspace. A binary crate and a library crate. A binary crate consists of a crate that
can run completely independent of all other crates with its own main function. A library crate is normally a crate when
there is certain logic that is shared between your binary crates like structs, functions or any other reusable code in
your workspace.

Creating the workspace

```bash
mkdir add
cd add
```

mkdir add - this will create the directory called add which will be for our new workspace

cd add - change directory into add

Once you are in the add directory, create a file Called Cargo.toml. this file is used for keeping track of all workspace
functionality.

Cargo.toml

```toml
[workspace]
resolver = "3"
```

Add the following above to the toml file. The word in brackets means that you are defining information for the Workspace
that we are trying to create. Resolver is the rust algorithm that determines which features get turned on for your
dependencies and which compatible versions get picked when solving the dependencies graph. resolver 3 is the latest for
the version of Rust that was released in 2024.

Next, we'll create the client binary crate which is used for the [iced](#setting-up-iced-1) desktop application.

```bash
cargo new client
```

Running cargo new also adds the new client to the members list in the main Cargo.toml file for this workspace.

```toml
[workspace]
resolver = "3"
members = ["client"]
```

At this point we should see a file structure that looks similar to this.

```text
|-- Cargo.lock
|-- Cargo.toml
|-- client/
    |-- Cargo.toml
    |-- src/
        |-- main.rs
|-- target/
```

The workspace will always only have one target directory. This directory is to keep track of all artifacts for the
workspace. The reason being that crates that are created in the workspace are meant to depend on one another when a
project is being built.

Creating the second package within the workspace. We will be creating a library crate as there is some code that is
needing to be shared between iced and Axum.

```bash
cargo new shared --lib
```

The main Cargo.toml file includes the following information.

```toml
[workspace]
resolver = "3"
members = ["client", "shared"]
```

You should now have the following directory structure for your workspace.

```text
|-- Cargo.lock
|-- Cargo.toml
|-- client/
    |-- Cargo.toml
    |-- src/
        |-- main.rs
|-- shared/
    |-- Cargo.toml
    |-- src/
        |-- lib.rs
|-- target/
```

In order to have the client depend on the shared library crate that was created. We need to add a path dependency to the
Cargo.toml in the client binary crate.

Filename: client/Cargo.toml

```toml
[dependencies]
shared = { path = "../shared" }
```

Cargo doesn't assume that crates belong to each other so we have to be explicit about adding the dependency path. Next
step would be to build the dependency tree.

```bash
cargo build
```

If you are wanting to run one of the creates independently of the other run the following command.

```bash
cargo run -p client
```

This runs the code in client/src/main.rs, which depends on shared crate. The only crate that still needs to be added is
the one for Axum which we can call server, and it is created exactly the same way that we created the client binary
crate.

I followed the following [Tutorial](https://doc.rust-lang.org/book/ch14-03-cargo-workspaces.html) for setting up the
workspace.

### [Setting up iced](#how-i-set-up-this-project-with-iced-axum-and-surreal-db)

Icen embraces the Elm Architecture as the most natural approach for architecting interactive applications. Therefore,
when using iced, we will be dealing with the four main ideas we introduce in iced: state, messages, update logic and
view logic.

- State (AppState): A struct holding your application's data
- Message (Message): An enum representing user interactions or events
- Update logic (update): A function that modifies the state when a message is received.
- View login (view): A function that renders widgets based on the current state.

When you have created a client workspace using the above information. Install the iced package into that directory.

```bash
cargo add iced -p client
```

The command above will add the iced crate to the toml file in the client directory under dependencies. Add the following
code to the main.rs file which will render a button using the dark theme where you can increment and decrement the
button.

```rust
use iced::widget::{button, column, container, text};
use iced::{Center, Element, Fill, Theme};

pub fn main() -> iced::Result {
    // 1. Initialize and run the application using the builder pattern
    iced::application(boot, update, view)
        .theme(Theme::Dark)
        .centered()
        .window_size((400.0, 300.0))
        .run()
}

// 2. Define your application state
struct AppState {
    count: i64,
}

// 3. Define your messages (events)
#[derive(Debug, Clone, Copy)]
enum Message {
    Increment,
    Decrement,
}

// 4. Initialize the state
fn boot() -> AppState {
    AppState { count: 0 }
}

// 5. Handle state transitions
fn update(state: &mut AppState, message: Message) {
    match message {
        Message::Increment => state.count += 1,
        Message::Decrement => state.count -= 1,
    }
}

// 6. Build the UI widgets
fn view(state: &AppState) -> Element<'_, Message> {
    let content = column![
        button("+").on_press(Message::Increment),
        text(state.count).size(30),
        button("-").on_press(Message::Decrement),
    ]
        .spacing(15)
        .align_x(Center);

    container(content)
        .width(Fill)
        .height(Fill)
        .center_x(Fill)
        .center_y(Fill)
        .into()
}
```

In order to run this program use the following command which will open iced in a display dialogue.

```bash
cargo run -p client
```

Note: The first build will take a moment as Cargo compiles the wgpu rendering backend and windowing dependencies.

### [Setting up Axum](#how-i-set-up-this-project-with-iced-axum-and-surreal-db)

### [Setting up Surreal DB](#how-i-set-up-this-project-with-iced-axum-and-surreal-db)

---

## [Getting Started](#table-of-content)

---

## [Setting up iced](#table-of-content)

This creates a new workspace called client

```bash
cargo new client
```

This adds the iced toolkit to the client workspace

```bash
cargo add iced -p client
```

[Tutorial](https://book.iced.rs/first-steps.html) to get a simple increment and decrement button to work with the iced
toolkit

---

## [Setting up Axum](#table-of-content)

This creates a new workspace called server

```bash
cargo new server
```

Add Axum and Tokio packages to the cargo.toml file

```bash
cargo add axum -p server
cargo add tokio --features full -p server
```

[Tutorial](https://www.rustfinity.com/blog/axum-rust-tutorial) to get a simple get and post request for a hello world
program

create a file call test.http this is where all the tests sit for the http requests

---

## [Setting up surreal DB](#table-of-content)

### Installing Podman

Development Setup: Podman on Windows

### 1. Installations

Install the official Podman CLI toolchain via Windows Package Manager:

```powershell
winget install Redhat.Podman
```

Note: If Podman is not recognized immediately after installation, ensure is added to Path

```powershell
[Environment]::SetEnvironmentVariable("Path", [Environment]::GetEnvironmentVariable("Path", "User") + ";C:\Program Files\RedHat\Podman", "User")
```

Restart your terminal session after updating environment variables.

Run the following commands to download and install as well as test Podman

```powershell
podman machine init
podman machine start
podman machine list
```

At the start of every new session in the morning run the following commands to start Podman

```powershell
podman machine start
podman start surrealdb
```

---

## [Project Structure](#table-of-content)

```text
|-- Cargo.toml
|-- src
    |-- main.rs
|-- client/
    |-- main.rs # Runs the main iced interface with increment and decrement buttons
    |-- app.rs # Main entry point into application
    |-- components/
        |-- mod.rs # Give right of passage for main.rs file into components directory
        |-- form.rs # This is the form that sits in teh modal box
        |-- modal.rs # Controls the flow of whenever a modal is called
|-- server/
    |-- src/
        |-- lib.rs # This is were all the server endpoints sit
        |-- main.rs # Runs a simple get and post request from the home route
        |-- health.rs # get health check for if server is running and healthy
        |-- memories.rs # Routes used for storing and fetching form data from DB
        |-- root.rs # home routes to server
    |-- tests/
        |-- integration_tests.rs # integration tests for all server endpoints post and get
    |-- test.http # Test Get and Post route from home path
|-- add_one/
```

---

# [Rust Documentation](#table-of-content)

To generate the rust documentation for the server run the following command

```bash
cargo doc -p server --open --no-deps --document-private-items
```

Explanation of the above command:

- cargo doc: runs the rust documentation
- -p server: only use documentation in the server crate
- --open: open the documentation when finished building
- --no-deps: only build the documents in my project no external dependencies
- --document-private-items: generate documentation for private functions and public functions

---

## [Credits](#table-of-content)

- [Creating a Cargo workspace](https://doc.rust-lang.org/book/ch14-03-cargo-workspaces.html)

---