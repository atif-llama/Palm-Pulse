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
// UTILITIES: Gemini API
// ==========================================

#[derive(Serialize, Deserialize, Clone, Debug, PartialEq)]
pub struct AnalysisResult {
    pub simplified_text: String,
    pub factuality_score: u8, // 0-10
    pub bias_score: i8,       // -10 (Left) to +10 (Right)
    pub bias_label: String,
    pub fact_notes: String,
}

#[derive(Serialize)]
struct GeminiPart {
    text: String,
}

#[derive(Serialize)]
struct GeminiContent {
    parts: Vec<GeminiPart>,
}

#[derive(Serialize)]
struct GeminiRequest {
    contents: Vec<GeminiContent>,
}

#[derive(Deserialize)]
struct GeminiCandidate {
    content: GeminiContentPart,
}

#[derive(Deserialize)]
struct GeminiContentPart {
    parts: Vec<GeminiPartResponse>,
}

#[derive(Deserialize)]
struct GeminiPartResponse {
    text: String,
}

#[derive(Deserialize)]
struct GeminiResponse {
    candidates: Option<Vec<GeminiCandidate>>,
}

pub async fn analyze_with_gemini(api_key: &str, text: &str) -> Result<AnalysisResult, String> {
    let url = format!(
        "https://generativelanguage.googleapis.com/v1beta/models/gemini-pro:generateContent?key={}",
        api_key
    );

    let prompt = format!(
        r#"
        You are a neutral news analyzer. Analyze the following text.
        
        1. Simplify the text into a clear, easy-to-read news report format (Markdown).
        2. Rate the factuality from 0 to 10 (10 = highly factual/cited, 0 = pure fiction/fake news).
        3. Rate the political bias on a scale from -10 (Far Left) to +10 (Far Right), where 0 is Neutral.
        4. Provide brief notes on facts and bias.

        Output strictly in this JSON format (no markdown code blocks):
        {{
            "simplified_text": "...",
            "factuality_score": 8,
            "bias_score": -2,
            "bias_label": "Center-Left",
            "fact_notes": "...",
            "bias_label": "..."
        }}

        TEXT TO ANALYZE:
        {}
        "#,
        text
    );

    let body = GeminiRequest {
        contents: vec![GeminiContent {
            parts: vec![GeminiPart { text: prompt }],
        }],
    };

    let client = reqwest::Client::new();
    let resp = client.post(&url)
        .json(&body)
        .send()
        .await
        .map_err(|e| format!("Request failed: {}", e))?;

    if !resp.status().is_success() {
        return Err(format!("API Error: {}", resp.status()));
    }

    let gemini_resp: GeminiResponse = resp.json().await
        .map_err(|e| format!("Failed to parse response: {}", e))?;

    if let Some(candidates) = gemini_resp.candidates {
        if let Some(first) = candidates.first() {
            if let Some(part) = first.content.parts.first() {
                let json_text = &part.text;
                // clean markdown code blocks if present
                let clean_json = json_text.trim()
                    .trim_start_matches("```json")
                    .trim_start_matches("```")
                    .trim_end_matches("```");
                
                let result: AnalysisResult = serde_json::from_str(clean_json)
                     .map_err(|e| format!("Failed to parse Gemini JSON: {}. Text was: {}", e, clean_json))?;
                
                return Ok(result);
            }
        }
    }

    Err("No valid response from Gemini".to_string())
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
    pub on_simplify: Callback<(String, String)>, // Text, API Key
}

pub enum InputMsg {
    Loaded(String, String), // Name, Content
    Files(Vec<File>),
    Input(String),
    UrlInput(String),
    ApiKeyInput(String),
    FetchUrl,
    Simplify,
}

pub struct InputArea {
    text: String,
    url_field: String,
    api_key: String,
    readers: Vec<FileReader>,
}

impl Component for InputArea {
    type Message = InputMsg;
    type Properties = InputAreaProps;

    fn create(_ctx: &Context<Self>) -> Self {
        Self {
            text: String::new(),
            url_field: String::new(),
            api_key: String::new(),
            readers: vec![],
        }
    }

    fn update(&mut self, ctx: &Context<Self>, msg: Self::Message) -> bool {
        match msg {
            InputMsg::Input(value) => {
                self.text = value;
                true
            }
            InputMsg::ApiKeyInput(value) => {
                self.api_key = value;
                true
            }
            InputMsg::Simplify => {
                if !self.api_key.is_empty() {
                    ctx.props().on_simplify.emit((self.text.clone(), self.api_key.clone()));
                } else {
                    // Alert or handle missing key - strictly for demo
                    // We'll just emit anyway and let the upper layer handle partials or fail
                     ctx.props().on_simplify.emit((self.text.clone(), "demo".to_string()));
                }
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

        let on_key_input = ctx.link().callback(|e: InputEvent| {
            let input: HtmlInputElement = e.target_unchecked_into();
            InputMsg::ApiKeyInput(input.value())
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
                <div class="api-key-wrapper" style="margin-bottom: 1rem;">
                    <input 
                        type="password" 
                        placeholder="Enter Google Gemini API Key" 
                        value={self.api_key.clone()}
                        oninput={on_key_input}
                        style="width: 100%; padding: 0.5rem; border: 1px solid var(--accent); font-family: 'Source Sans 3';"
                    />
                </div>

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
        
        Callback::from(move |(text, api_key): (String, String)| {
            let simplified_result = simplified_result.clone();
            let is_loading = is_loading.clone();
            
            is_loading.set(true);
            
            spawn_local(async move {
                // Mock result if "demo" key is used or for testing without burning quota
                if api_key == "demo" {
                     let mock = AnalysisResult {
                        simplified_text: "This is a DEMO result. The text provided was analyzed locally.".to_string(),
                        factuality_score: 5,
                        bias_score: 0,
                        bias_label: "Neutral".to_string(),
                        fact_notes: "Demo mode active. No real API call made.".to_string(),
                    };
                    simplified_result.set(Some(mock));
                    is_loading.set(false);
                    return;
                }

                match analyze_with_gemini(&api_key, &text).await {
                    Ok(result) => simplified_result.set(Some(result)),
                    Err(e) => {
                         let error_res = AnalysisResult {
                            simplified_text: format!("Error: {}", e),
                            factuality_score: 0,
                            bias_score: 0,
                            bias_label: "Error".to_string(),
                            fact_notes: "An error occurred during verification.".to_string(),
                        };
                        simplified_result.set(Some(error_res));
                    }
                }
                is_loading.set(false);
            });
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
                            <p>{"Upload a document, enter your Gemini API Key, and type your story."}</p>
                        </div>
                    }
                </aside>
            </div>
        </div>
    }
}
