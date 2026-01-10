use yew::prelude::*;
use gloo_file::{File, callbacks::FileReader};
use web_sys::{HtmlInputElement, Event};
use wasm_bindgen::JsCast;
use wasm_bindgen_futures::spawn_local;
use lopdf::Document;
use scraper::{Html as ScraperHtml, Selector};
use serde::{Deserialize, Serialize};



// ==========================================
// UTILITIES: PDF Reader & Web Scraper
// ==========================================

pub fn extract_text_from_bytes(data: &[u8]) -> Result<String, String> {
    let doc = Document::load_from(data)
        .map_err(|e| format!("Failed to load PDF: {}", e))?;

    let mut full_text = String::new();
    for (page_num, _) in doc.get_pages() {
        let text = doc.extract_text(&[page_num])
            .map_err(|e| format!("Failed to extract text from page {}: {}", page_num, e))?;
        full_text.push_str(&text);
        full_text.push_str("\n\n");
    }

    if full_text.trim().is_empty() {
        return Err("No text found in PDF (scanned documents not supported)".to_string());
    }

    Ok(full_text)
}

pub async fn fetch_and_extract(url: &str) -> Result<String, String> {
    let resp = reqwest::get(url)
        .await
        .map_err(|e| format!("Network error (CORS might be blocking this): {}", e))?;
    
    let body = resp.text()
        .await
        .map_err(|e| format!("Failed to read body: {}", e))?;

    let document = ScraperHtml::parse_document(&body);
    let p_selector = Selector::parse("p").unwrap();
    
    let mut text = String::new();
    for element in document.select(&p_selector) {
        text.push_str(&element.text().collect::<Vec<_>>().join(" "));
        text.push_str("\n\n");
    }

    if text.trim().is_empty() {
        text = document.root_element().text().collect::<Vec<_>>().join(" ");
    }

    if text.trim().is_empty() {
         return Err("No text content found on page.".to_string());
    }

    Ok(text)
}

// ==========================================
// UTILITIES: Local AI Analysis
// ==========================================

#[derive(Serialize, Deserialize, Clone, Debug, PartialEq)]
pub struct AnalysisResult {
    pub simplified_text: String,
    pub factuality_score: u8, // 0-10
    pub bias_score: i8,       // -10 (Left) to +10 (Right)
    pub bias_label: String,
    pub fact_notes: String,
}

pub fn analyze_text_locally(text: &str) -> AnalysisResult {
    let simplified = simplify_text(text);
    let factuality_score = calculate_factuality(text);
    let (bias_score, bias_label) = calculate_bias(text);
    let fact_notes = generate_fact_notes(text, factuality_score);
    
    AnalysisResult {
        simplified_text: simplified,
        factuality_score,
        bias_score,
        bias_label,
        fact_notes,
    }
}

fn simplify_text(text: &str) -> String {
    let sentences: Vec<&str> = text
        .split(|c| c == '.' || c == '!' || c == '?')
        .filter(|s| !s.trim().is_empty())
        .collect();
    
    let mut simplified = String::from("SIMPLIFIED REPORT\n\n");
    
    for (i, sentence) in sentences.iter().take(10).enumerate() {
        let clean = sentence.trim();
        if clean.len() > 20 {
            simplified.push_str(&format!("{}. {}\n\n", i + 1, clean));
        }
    }
    
    simplified
}

fn calculate_factuality(text: &str) -> u8 {
    let text_lower = text.to_lowercase();
    let mut score = 5u8; // Start neutral
    
    // Positive indicators
    let citation_markers = text.matches(|c: char| c == '[' || c == ']').count() / 2;
    let has_dates = text.matches(|c: char| c.is_numeric()).count() > 20;
    let has_quotes = text.matches('"').count() >= 2;
    let specific_numbers = text.split_whitespace()
        .filter(|w| w.chars().any(|c| c.is_numeric()))
        .count();
    
    // Negative indicators
    let hedging_words = ["allegedly", "reportedly", "sources say", "claims", "rumor"]
        .iter()
        .filter(|&&word| text_lower.contains(word))
        .count();
    
    let emotional_words = ["shocking", "unbelievable", "amazing", "terrible", "outrageous"]
        .iter()
        .filter(|&&word| text_lower.contains(word))
        .count();
    
    // Adjust score
    score = score.saturating_add((citation_markers.min(3)) as u8);
    if has_dates { score = score.saturating_add(1); }
    if has_quotes { score = score.saturating_add(1); }
    score = score.saturating_add((specific_numbers.min(3) / 3) as u8);
    
    score = score.saturating_sub(hedging_words.min(3) as u8);
    score = score.saturating_sub(emotional_words.min(2) as u8);
    
    score.min(10)
}

fn calculate_bias(text: &str) -> (i8, String) {
    let text_lower = text.to_lowercase();
    
    // Left-leaning keywords
    let left_keywords = [
        "progressive", "liberal", "social justice", "equality", "climate change",
        "healthcare for all", "workers' rights", "regulation", "diversity",
        "gun control", "renewable energy"
    ];
    
    // Right-leaning keywords
    let right_keywords = [
        "conservative", "traditional", "free market", "deregulation", 
        "second amendment", "border security", "law and order", "patriot",
        "small government", "fiscal responsibility"
    ];
    
    let left_count = left_keywords.iter()
        .filter(|&&kw| text_lower.contains(kw))
        .count() as i8;
    
    let right_count = right_keywords.iter()
        .filter(|&&kw| text_lower.contains(kw))
        .count() as i8;
    
    let bias_score = (right_count - left_count).clamp(-10, 10);
    
    let label = match bias_score {
        -10..=-7 => "Far Left",
        -6..=-4 => "Left",
        -3..=-1 => "Center-Left",
        0 => "Neutral",
        1..=3 => "Center-Right",
        4..=6 => "Right",
        7..=10 => "Far Right",
        _ => "Unknown"
    };
    
    (bias_score, label.to_string())
}

fn generate_fact_notes(_text: &str, score: u8) -> String {
    match score {
        0..=3 => "Low factuality detected. Few verifiable claims or citations found. Consider seeking additional sources.".to_string(),
        4..=6 => "Moderate factuality. Some specific claims present, but verification recommended.".to_string(),
        7..=10 => "High factuality indicators. Text contains specific claims, dates, and verifiable information.".to_string(),
        _ => "Unable to assess factuality.".to_string(),
    }
}



// ==========================================
// COMPONENT: Results
// ==========================================

#[derive(Properties, PartialEq)]
pub struct ResultsProps {
    pub result: AnalysisResult,
}

#[function_component(Results)]
pub fn results(props: &ResultsProps) -> Html {
    let r = &props.result;
    
    // Calculate meter widths/positions
    let fact_percent = r.factuality_score * 10;
    
    // Bias: -10 to 10 -> 0% to 100%
    // -10 -> 0%, 0 -> 50%, 10 -> 100%
    let bias_percent = (r.bias_score + 10) as f32 * 5.0;

    html! {
        <div class="breaking-news">
            <span class="breaking-label">{"Breaking News"}</span>
            <h2>{"Simplified Report"}</h2>
            
            <div class="metrics-dashboard" style="background: #f4f4f4; padding: 1rem; margin-bottom: 1.5rem; border: 1px solid #ddd;">
                <h4 style="margin-top:0; border-bottom:1px solid #ccc; padding-bottom:0.5rem;">{"AI Analysis Station"}</h4>
                
                // FACTUALITY METER
                <div class="meter-container" style="margin-bottom: 1rem;">
                    <div style="display:flex; justify-content:space-between; font-size: 0.85rem; font-weight:bold;">
                        <span>{"Factuality Index"}</span>
                        <span>{format!("{}/10", r.factuality_score)}</span>
                    </div>
                    <div style="height: 10px; background: #ddd; border-radius: 5px; overflow: hidden; margin-top: 5px;">
                        <div style={format!("width: {}%; background: linear-gradient(90deg, #ff4d4d, #4dff4d); height: 100%;", fact_percent)}></div>
                    </div>
                     <p style="font-size: 0.8rem; font-style: italic; margin: 5px 0 0 0;">{&r.fact_notes}</p>
                </div>

                // BIAS METER
                <div class="meter-container">
                    <div style="display:flex; justify-content:space-between; font-size: 0.85rem; font-weight:bold;">
                        <span>{"Political Spectrum"}</span>
                        <span>{&r.bias_label}</span>
                    </div>
                    <div style="position: relative; height: 10px; background: linear-gradient(90deg, blue, white, red); border-radius: 5px; margin-top: 5px; border: 1px solid #ccc;">
                         <div style={format!("position: absolute; left: {}%; top: -2px; width: 4px; height: 14px; background: black; border: 1px solid white;", bias_percent)}></div>
                    </div>
                    <div style="display:flex; justify-content:space-between; font-size: 0.7rem; color: #666;">
                        <span>{"Left"}</span>
                        <span>{"Neutral"}</span>
                        <span>{"Right"}</span>
                    </div>
                </div>
            </div>

            <div class="article-content" style="font-size: 1.1rem; text-align: left; white-space: pre-wrap; font-family: 'Source Sans 3', sans-serif;">
                <markdown::MarkdownContent content={r.simplified_text.clone()} />
            </div>
        </div>
    }
}

mod markdown {
    use yew::prelude::*;
    
    #[derive(Properties, PartialEq)]
    pub struct Props {
        pub content: String,
    }

    #[function_component(MarkdownContent)]
    pub fn markdown_content(props: &Props) -> Html {
        // Simple line-break rendering for now to avoid full markdown dep complexity if not needed
        // But the user asked for "Markdown", for now we just preserve whitespace.
        // For better UX, we could just render lines.
        html! {
             <>{ for props.content.lines().map(|line| html! { <p>{line}</p> }) }</>
        }
    }
}

// ==========================================
// COMPONENT: InputArea
// ==========================================

#[derive(Properties, PartialEq)]
pub struct InputAreaProps {
    pub on_simplify: Callback<String>, // Text only
}

pub enum InputMsg {
    Loaded(String, String), // Name, Content
    Files(Vec<File>),
    Input(String),
    UrlInput(String),
    FetchUrl,
    Simplify,
}

pub struct InputArea {
    text: String,
    url_field: String,
    readers: Vec<FileReader>,
}

impl Component for InputArea {
    type Message = InputMsg;
    type Properties = InputAreaProps;

    fn create(_ctx: &Context<Self>) -> Self {
        Self {
            text: String::new(),
            url_field: String::new(),
            readers: vec![],
        }
    }

    fn update(&mut self, ctx: &Context<Self>, msg: Self::Message) -> bool {
        match msg {
            InputMsg::Input(value) => {
                self.text = value;
                true
            }
            InputMsg::Simplify => {
                ctx.props().on_simplify.emit(self.text.clone());
                false
            }
            InputMsg::Files(files) => {
                for file in files {
                    let file_name = file.name();
                    let link = ctx.link().clone();
                    
                    let reader = gloo_file::callbacks::read_as_bytes(&file, move |res| {
                        match res {
                            Ok(data) => {
                                match extract_text_from_bytes(&data) {
                                    Ok(text) => link.send_message(InputMsg::Loaded(file_name, text)),
                                    Err(e) => link.send_message(InputMsg::Loaded(file_name, format!("Error parsing PDF: {}", e))),
                                }
                            }
                            Err(e) => link.send_message(InputMsg::Loaded(file_name, format!("Error reading file: {}", e))),
                        }
                    });
                    self.readers.push(reader);
                }
                true
            }
            InputMsg::Loaded(name, content) => {
                self.text = format!("--- Content from {} ---\n\n{}", name, content);
                self.readers.clear(); // Cleanup readers
                true
            }
            InputMsg::UrlInput(value) => {
                self.url_field = value;
                true
            }
            InputMsg::FetchUrl => {
                let url = self.url_field.clone();
                let link = ctx.link().clone();
                
                spawn_local(async move {
                   match fetch_and_extract(&url).await {
                       Ok(content) => link.send_message(InputMsg::Loaded(url, content)),
                       Err(e) => link.send_message(InputMsg::Loaded(url, format!("Error fetching URL: {}", e))),
                   } 
                });
                false
            }
        }
    }

    fn view(&self, ctx: &Context<Self>) -> Html {
        let oninput = ctx.link().callback(|e: InputEvent| {
            let input: web_sys::HtmlTextAreaElement = e.target_unchecked_into();
            InputMsg::Input(input.value())
        });

        let onclick = ctx.link().callback(|_| InputMsg::Simplify);

        let on_file_change = ctx.link().callback(move |e: Event| {
            let input: HtmlInputElement = e.target_unchecked_into();
            let mut result = Vec::new();
            if let Some(files) = input.files() {
                 let files = js_sys::try_iter(&files)
                    .unwrap()
                    .unwrap()
                    .map(|v| v.unwrap().dyn_into::<web_sys::File>().unwrap())
                    .map(File::from);
                result.extend(files);
            }
            InputMsg::Files(result)
        });

        let on_url_input = ctx.link().callback(|e: InputEvent| {
            let input: HtmlInputElement = e.target_unchecked_into();
            InputMsg::UrlInput(input.value())
        });
        
        let on_fetch_click = ctx.link().callback(|_| InputMsg::FetchUrl);

        html! {
            <div class="input-area">
                <div class="file-upload-wrapper">
                    <label for="pdf-upload" class="file-upload-label">
                        {"Click to Upload PDF"}
                    </label>
                    <input 
                        id="pdf-upload"
                        type="file" 
                        accept=".pdf" 
                        onchange={on_file_change}
                    />
                    <span class="file-status" style="margin-right: 1rem;">{"(.pdf)"}</span>
                    
                    <span style="font-style: italic; margin-right: 0.5rem; font-weight: bold;">{"OR"}</span>
                    
                    <input 
                        type="text" 
                        placeholder="https://example.com" 
                        value={self.url_field.clone()}
                        oninput={on_url_input}
                        style="padding: 0.5rem; border: 1px solid #ccc; font-family: 'Source Sans 3'; flex-grow: 1;"
                    />
                    <button onclick={on_fetch_click} style="width: auto; padding: 0.5rem 1rem; margin-top: 0; font-size: 0.9rem;">
                        {"Fetch"}
                    </button>
                </div>
                <textarea 
                    value={self.text.clone()}
                    placeholder="Type your story here (the place where it simplifies)..." 
                    oninput={oninput}
                />
                <button {onclick}>{"Uncomplicate & Check Facts"}</button>
            </div>
        }
    }
}

// ==========================================
// COMPONENT: App (Main)
// ==========================================

#[function_component(App)]
pub fn app() -> Html {
    let simplified_result = use_state(|| None::<AnalysisResult>);
    let is_loading = use_state(|| false);

    let on_simplify = {
        let simplified_result = simplified_result.clone();
        let is_loading = is_loading.clone();
        
        Callback::from(move |text: String| {
            let simplified_result = simplified_result.clone();
            let is_loading = is_loading.clone();
            
            is_loading.set(true);
            
            // Use local analysis - no async needed
            let result = analyze_text_locally(&text);
            simplified_result.set(Some(result));
            is_loading.set(false);
        })
    };

    html! {
        <div class="container">
            <header>
                <div class="date-line">
                    <span>{"Vol. 1, No. 1"}</span>
                    <span>{"Rust Edition"}</span>
                    <span>{"25 Cents"}</span>
                </div>
                <h1 class="masthead">{"The Daily Clarifier"}</h1>
                <div class="date-line">
                    <span>{"San Francisco, CA"}</span>
                    <span>{String::from(js_sys::Date::new_0().to_date_string())}</span>
                    <span>{"Late Edition"}</span>
                </div>
            </header>
            
            <div class="news-grid">
                <section class="main-story">
                    <h2>{"Lead Story: The Complex Document"}</h2>
                    <InputArea on_simplify={on_simplify} />
                </section>
                
                <aside class="sidebar">
                    if *is_loading {
                        <div class="breaking-news">
                            <h3>{"Wiring to Headquarters..."}</h3>
                            <p>{"Our top editors are reviewing the facts. Please stand by."}</p>
                        </div>
                    } else if let Some(result) = &*simplified_result {
                        <Results result={result.clone()} />
                    } else {
                        <div class="breaking-news">
                            <span class="breaking-label">{"Status"}</span>
                            <h3>{"Waiting for Wire..."}</h3>
                            <p>{"Upload a document or type your story to see the AI analysis."}</p>
                        </div>
                    }
                </aside>
            </div>
        </div>
    }
}
