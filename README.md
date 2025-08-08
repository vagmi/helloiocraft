# Real-Time TUI Eventing System Example

This project demonstrates a robust architecture for building real-time, event-driven Terminal User Interfaces (TUIs) in Rust. It uses `iocraft` for the UI framework and `tokio` for asynchronous operations, showcasing how to handle background tasks and state updates cleanly.

The example application is a simple real-time log stream viewer.

## Core Architecture

This application follows a unidirectional data flow pattern, which helps in managing state and keeping the UI and business logic decoupled.

```text
+------------------+      +-----------------+      +----------------+
| Background Task  |----->|   AppAction     |----->|   Event Loop   |
| (e.g., Log Gen)  |      | (via mpsc chan) |      | (tokio task)   |
+------------------+      +-----------------+      +----------------+
                                                         |
                                                         | 1. Updates state
                                                         V
                                                 +----------------+
                                                 |   Shared State |
                                                 | (Arc<RwLock>)  |
                                                 +----------------+
                                                         ^
                                                         | 3. Reads state
                                                         |
+------------------+      +-----------------+      +----------------+
| UI Rerender      |<-----| Rerender Signal |<-----|   Event Loop   |
| (iocraft hooks)  |      | (via mpsc chan) |      | (2. Sends signal)|
+------------------+      +-----------------+      +----------------+
```

### Key Components

1.  **State (`AppState`)**: A single struct that holds the entire state of the application. It's wrapped in an `Arc<RwLock<...>>` to allow for safe, shared access between the UI and background tasks.

2.  **Actions (`AppAction`)**: An enum that represents all possible state changes. Background tasks don't modify the state directly; instead, they dispatch actions. In this example, we only have `NewMessage(String)`.

3.  **Event Loop (`event_loop`)**: An asynchronous `tokio` task that acts as a central hub. It listens for `AppAction`s on a channel, and is the *only* part of the application allowed to write to the `AppState`. After updating the state, it sends a simple signal to the UI to notify it that it needs to rerender.

4.  **UI Components (`iocraft`)**: The UI is built from declarative components.
    *   **`ContextProvider`**: Makes the shared `AppState` available to all child components.
    *   **`App`**: The root component. It contains a `use_future` hook that listens for rerender signals from the event loop, forcing the UI to update when a signal is received.
    *   **`MessageList`**: A child component that gets read-only access to the `AppState` from the context and renders the list of messages.

5.  **Communication Channels (`tokio::sync::mpsc`)**: Tokio's message-passing channels are used to communicate between different parts of the application:
    *   **Action Channel**: Used by background tasks to send `AppAction`s to the `event_loop`.
    *   **Rerender Channel**: Used by the `event_loop` to signal the UI that state has changed and a rerender is needed.

## How It Works: A Step-by-Step Flow

1.  A background `tokio` task simulates a log source, generating a new log entry every 500ms.
2.  For each new entry, it creates an `AppAction::NewMessage` and sends it to the **Action Channel**.
3.  The `event_loop` task is constantly listening on the receiving end of the **Action Channel**.
4.  When it receives a `NewMessage` action, it locks the `AppState`, adds the new message with a timestamp, and then unlocks it.
5.  Immediately after, the `event_loop` sends a unit `()` signal to the **Rerender Channel**.
6.  The root `App` component's `use_future` hook is listening on the receiving end of the **Rerender Channel**. When it receives the signal, it updates its internal state, which triggers a full rerender of the UI by `iocraft`.
7.  During the rerender, the `MessageList` component accesses the now-updated `AppState` and draws the new message on the screen.

This pattern ensures that state mutations are centralized and predictable, and the UI is a simple, reactive reflection of the current state.

## How to Run

1.  Ensure you have Rust and Cargo installed.
2.  Clone the repository.
3.  Run the application:
    ```bash
    cargo run
    ```

## Key Crates Used

*   [`iocraft`](https://crates.io/crates/iocraft): A declarative TUI framework for Rust, inspired by React.
*   [`tokio`](https://crates.io/crates/tokio): The asynchronous runtime for Rust.
*   [`anyhow`](https://crates.io/crates/anyhow): For flexible error handling.
*   [`chrono`](https://crates.io/crates/chrono): For handling timestamps.
