use iocraft::prelude::*;
use std::{sync::{Arc, RwLock}, time::Duration};
use tokio::sync::{mpsc, Mutex};
use anyhow::Result;

//=========================================================
// 1. STATE AND ACTIONS
//=========================================================

/// A simple message entry with a timestamp.
#[derive(Clone, Debug)]
pub struct Message {
    pub content: String,
    pub ts: String,
}

/// The entire state of our application.
#[derive(Clone, Debug, Default)]
pub struct AppState {
    pub messages: Vec<Message>,
}

/// The only action our app can receive from background tasks.
pub enum AppAction {
    NewMessage(String),
}

//=========================================================
// 2. UI COMPONENTS
//=========================================================

/// A component to display the list of messages.
#[component]
fn MessageList(mut hooks: Hooks) -> impl Into<AnyElement<'static>> {
    // Get read-only access to the application state from the context.
    // let state = hooks.use_context::<AppState>();
    let mut state = hooks.use_state(|| AppState::default());
    let shared_state = hooks.use_context::<Arc<RwLock<AppState>>>();

    element! {
        View(
            border_style: BorderStyle::Round,
            border_color: Color::Cyan,
            flex_direction: FlexDirection::Column,
            padding: 1,
            flex_grow: 1.0,
        ) {
            // Use the iocraft iteration syntax to render each message.
            #(shared_state.read().unwrap().messages.iter().map(|msg| element! {
                View(margin_bottom: 1) {
                    Text(content: format!("[{}] ", msg.ts), color: Color::Yellow)
                    Text(content: msg.content.clone())
                }
            }))
        }
    }
}

/// The root component of our application.
#[component]
fn App(props: &AppProps, mut hooks: Hooks) -> impl Into<AnyElement<'static>> {
    let mut i = hooks.use_state(|| 0);
    if let Some(rx_mut) = &props.rx {
        let rx = rx_mut.clone();
        hooks.use_future(async move {
            let mut rx = rx.lock().await;
            while let Some(_) = rx.recv().await {
                // Force rerender
                i += 1;
            }
        });
    }

    element! {
        View(
            width: 100pct,
            height: 100pct,
            flex_direction: FlexDirection::Column,
            padding: 1,
            align_items: AlignItems::Center,
        ) {
            Text(
                content: "Real-Time Log Stream",
                weight: Weight::Bold,
                decoration: TextDecoration::Underline,
            )

            // Render the child component that displays the messages.
            MessageList()
        }
    }
}

// Props for our root component to receive the channel.
#[derive(Props, Default)]
struct AppProps {
    rx: Option<Arc<Mutex<mpsc::UnboundedReceiver<()>>>>,
}

async fn event_loop(mut rx: mpsc::Receiver<AppAction>, shared_state: Arc<RwLock<AppState>>, tx_rerender: mpsc::UnboundedSender<()>) {
    while let Some(action) = rx.recv().await {
        match action {
            AppAction::NewMessage(content) => {
                let now = chrono::Local::now();
                let mut state = shared_state.write().unwrap();
                state.messages.push(Message {
                    content,
                    ts: now.format("%T").to_string(),
                });
                tx_rerender.send(()).unwrap(); // Notify the UI to rerender.
            }
        }
    }
}


//=========================================================
// 3. MAIN FUNCTION (SETUP AND EXECUTION)
//=========================================================

#[tokio::main]
async fn main() -> Result<()> {
    // Create a channel for communication between background tasks and the UI.
    let (tx, rx) = mpsc::channel(32);
    let (tx_rerender, rx_rerender) = mpsc::unbounded_channel::<()>();

    // Spawn a background Tokio task to simulate receiving SSE events.
    tokio::spawn(async move {
        let mut counter = 0;
        loop {
            // Wait for 3 seconds.
            tokio::time::sleep(Duration::from_millis(500)).await;
            counter += 1;
            let message = format!("Log entry #{}", counter);

            // Send a new message action to the UI.
            if tx.send(AppAction::NewMessage(message)).await.is_err() {
                // The receiver has been dropped, so the UI has closed.
                // We can exit the loop.
                break;
            }
        }
    });
    let app_state_shareable = Arc::new(RwLock::new(AppState::default()));
    tokio::spawn(event_loop(rx, app_state_shareable.clone(), tx_rerender.clone()));
    let rx_mutex = Arc::new(Mutex::new(rx_rerender));

    // The root of our UI.
    let mut ui = element! {
        // The ContextProvider makes AppState available to App and all its children.
        ContextProvider(value: Context::owned(app_state_shareable.clone())) {
            // Pass the receiver end of the channel to the App component as a prop.
            App(rx: Some(rx_mutex.clone()) )
        }
    };

    // Run the TUI. The `.run()` method handles the render loop and awaits its completion.
    let _ = ui.render_loop().await;

    Ok(())
}
