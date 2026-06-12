// ============================================
// Moringa AI Capstone Project - Beginner's Toolkit with GenAI
// Title: "Prompt-Powered Kickstart: Building a Beginner's Toolkit for Rust + Iced GUI"
// Author: Fawcett Simiyu
// Date: 2026
// Description: A beautiful desktop app that fetches random dad jokes from an API
// Bonus Features: Themed Hello World, API integration, loading states, error handling
// ============================================

// Import necessary modules from Iced GUI framework
use iced::{
    widget::{button, container, text, Column},
    Alignment, Application, Command, Element, Length, Settings, Theme,
};
use serde::Deserialize; // For parsing JSON API responses

// ============================================
// MESSAGE ENUM - Defines all possible user interactions
// ============================================
#[derive(Debug, Clone)]
enum Message {
    FetchJoke,                                    // User clicked the joke button
    JokeReceived(Result<String, String>),        // API response (success or error)
}

// ============================================
// APP STATE STRUCT - Stores all application data
// ============================================
struct JokeApp {
    current_joke: String,           // The currently displayed joke text
    loading: bool,                  // Whether we're waiting for API response
    error_message: Option<String>,  // Stores error if API fails
    joke_count: u32,                // Counter for how many jokes fetched
}

// ============================================
// MAIN ENTRY POINT
// ============================================
fn main() -> iced::Result {
    // Configure window settings - using simple tuple for size in Iced 0.10
    let settings = Settings {
        window: iced::window::Settings {
            size: (600, 500),           // 600x500 pixel window (tuple format)
            resizable: true,             // Allow resizing
            decorations: true,           // Show window borders
            ..Default::default()
        },
        ..Default::default()
    };
    
    // Launch the application
    JokeApp::run(settings)
}

// ============================================
// IMPLEMENT ICED APPLICATION TRAIT
// ============================================
impl Application for JokeApp {
    type Executor = iced::executor::Default;  // Default async executor
    type Flags = ();                           // No startup flags needed
    type Message = Message;                    // Our message type
    type Theme = Theme;                        // Use Iced's built-in themes

    // Initialize the app with default state
    fn new(_flags: ()) -> (Self, Command<Message>) {
        (
            Self {
                current_joke: String::new(),           // No joke initially
                loading: false,                        // Not loading
                error_message: None,                   // No errors
                joke_count: 0,                         // Zero jokes fetched
            },
            Command::none(),                           // No initial commands
        )
    }

    // Set the window title
    fn title(&self) -> String {
        String::from("Joke Teller Pro - Moringa AI Capstone | Fawcett Simiyu")
    }

    // Set the theme (using Dark mode for better contrast)
    fn theme(&self) -> Theme {
        Theme::Dark
    }

    // Handle all user interactions and API responses
    fn update(&mut self, message: Message) -> Command<Message> {
        match message {
            // User clicked the button to fetch a joke
            Message::FetchJoke => {
                self.loading = true;                    // Show loading state
                self.current_joke.clear();              // Clear old joke
                self.error_message = None;              // Clear old errors
                // Start async API call
                Command::perform(fetch_joke(), Message::JokeReceived)
            }
            
            // API response received (success or error)
            Message::JokeReceived(result) => {
                self.loading = false;                    // Hide loading state
                match result {
                    Ok(joke) => {
                        self.current_joke = joke;        // Store the joke
                        self.joke_count += 1;             // Increment counter
                        self.error_message = None;        // Clear errors
                    }
                    Err(e) => {
                        self.error_message = Some(e);     // Store error message
                        self.current_joke = String::new(); // Clear any partial joke
                    }
                }
                Command::none()
            }
        }
    }

    // Build the user interface (the view)
    fn view(&self) -> Element<'_, Message> {
        // Create the header/title with styling
        let title = text("Joke Teller Pro")
            .size(48);
        
        // Subtitle with student info
        let subtitle = text("Moringa AI Capstone | Fawcett Simiyu | Rust + Iced")
            .size(18);
        
        // Counter display (shows how many jokes fetched)
        let counter_text = format!("Jokes fetched: {}", self.joke_count);
        let counter = text(counter_text)
            .size(16);
        
        // JOKE DISPLAY AREA (changes based on state)
        let joke_content = if self.loading {
            // LOADING STATE
            text("Fetching a hilarious joke for you...")
                .size(22)
        } else if let Some(error) = &self.error_message {
            // ERROR STATE
            text(format!("Oops! {}\n\nClick the button to try again!", error))
                .size(18)
        } else if self.current_joke.is_empty() {
            // WELCOME STATE - First launch, no joke yet
            text("Welcome! Click the button below for a laugh")
                .size(20)
        } else {
            // JOKE DISPLAY - Show the fetched joke
            text(&self.current_joke)
                .size(24)
        };
        
        // Style the joke area with a background box
        let joke_container = container(joke_content)
            .width(Length::Fill)
            .height(Length::from(150))
            .padding(20)
            .style(iced::theme::Container::Box);
        
        // BUTTON SECTION
        let fetch_button = if self.loading {
            // Disabled button style when loading
            button(text("Loading..."))
                .style(iced::theme::Button::Secondary)
        } else {
            // Active button
            button(text("Tell Me a Joke!"))
                .style(iced::theme::Button::Primary)
        }
        .on_press(Message::FetchJoke)
        .padding(15);
        
        // INSTRUCTIONS SECTION
        let instructions = text("Tip: Click the button for endless dad jokes!")
            .size(14);
        
        // ASSEMBLE THE MAIN COLUMN (vertical layout)
        let content = Column::new()
            .spacing(25)                    // Space between elements
            .padding(40)                   // Padding around edges
            .align_items(Alignment::Center) // Center everything
            .push(title)                   // Add title
            .push(subtitle)                // Add subtitle
            .push(horizontal_rule())       // Add divider line
            .push(counter)                 // Add joke counter
            .push(joke_container)          // Add joke display area
            .push(fetch_button)            // Add fetch button
            .push(instructions);           // Add tip text
        
        // Wrap everything in a container with centering
        container(content)
            .width(Length::Fill)
            .height(Length::Fill)
            .center_x()
            .center_y()
            .into()
    }
}

// ============================================
// HELPER FUNCTION: Creates a horizontal divider rule
// ============================================
fn horizontal_rule() -> iced::Element<'static, Message> {
    text("---------------------------------------------------")
        .size(20)
        .into()
}

// ============================================
// ASYNC FUNCTION: Fetches a joke from the Dad Joke API
// ============================================
async fn fetch_joke() -> Result<String, String> {
    // Create HTTP client
    let client = reqwest::Client::new();
    
    // Send GET request to the joke API
    let response = client
        .get("https://icanhazdadjoke.com/")
        .header("Accept", "application/json")  // Tell API we want JSON
        .header("User-Agent", "MoringaAI-Capstone/1.0")  // Be a good citizen
        .send()
        .await
        .map_err(|e| format!("Network error: {}. Check your internet!", e))?;
    
    // Check if request was successful
    if !response.status().is_success() {
        return Err(format!("API error: Status {}", response.status()));
    }
    
    // Parse JSON response into our struct
    let joke_response: JokeResponse = response
        .json()
        .await
        .map_err(|e| format!("Failed to parse joke: {}", e))?;
    
    // Return just the joke text
    Ok(joke_response.joke)
}

// ============================================
// JSON RESPONSE STRUCT - Matches API format
// ============================================
#[derive(Deserialize, Debug)]
struct JokeResponse {
    joke: String,  // The actual joke text
}
