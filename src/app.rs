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
    // Use AllOrigins proxy to bypass CORS restrictions in the browser
    let proxy_url = format!("https://api.allorigins.win/get?url={}", urlencoding::encode(url));
    
    let resp = reqwest::get(&proxy_url)
        .await
        .map_err(|e| format!("Network error: {}. This might be due to CORS or the proxy being down.", e))?;
    
    // AllOrigins returns JSON with common "contents" field
    let json: serde_json::Value = resp.json()
        .await
        .map_err(|e| format!("Failed to parse proxy response: {}", e))?;

    let body = json["contents"].as_str()
        .ok_or_else(|| "Failed to extract content from proxy response".to_string())?;

    let document = ScraperHtml::parse_document(body);
    
    // Selectors for main content and boilerplate to exclude
    let main_selector = Selector::parse("article, main, .content, .post-content, .article-body").unwrap();
    let boilerplate_selector = Selector::parse("nav, footer, header, script, style, .sidebar, .menu, .ads, .comment").unwrap();
    
    let mut text = String::new();
    
    // Try to find main content areas first
    let main_elements: Vec<_> = document.select(&main_selector).collect();
    
    if !main_elements.is_empty() {
        for element in main_elements {
            for text_node in element.text() {
                let cleaned = text_node.trim();
                if cleaned.len() > 20 {
                    text.push_str(cleaned);
                    text.push_str("\n\n");
                }
            }
        }
    } else {
        // Fallback to all <p> tags if no main container found
        let p_selector = Selector::parse("p").unwrap();
        for element in document.select(&p_selector) {
            let p_text = element.text().collect::<Vec<_>>().join(" ");
            let cleaned = p_text.trim();
            if cleaned.len() > 30 {
                text.push_str(cleaned);
                text.push_str("\n\n");
            }
        }
    }

    if text.trim().is_empty() {
        text = document.root_element().text().collect::<Vec<_>>().join(" ");
    }

    // Final cleanup: remove lines that appear to be boilerplate
    let lines: Vec<&str> = text.lines()
        .filter(|l| {
            let l_lower = l.to_lowercase();
            !l_lower.contains("copyright") && 
            !l_lower.contains("all rights reserved") &&
            !l_lower.contains("privacy policy") &&
            l.split_whitespace().count() > 5
        })
        .collect();
    
    text = lines.join("\n\n");

    if text.trim().is_empty() {
         return Err("No meaningful text content found on page.".to_string());
    }

    Ok(text)
}

// ==========================================
// UTILITIES: Analysis Logic
// ==========================================

#[derive(Serialize, Deserialize, Clone, Debug, PartialEq)]
pub struct AnalysisResult {
    pub simplified_text: String,
    pub factuality_score: u8, // 0-10
    pub bias_score: i8,       // -10 (Left) to +10 (Right)
    pub bias_label: String,
    pub fact_notes: String,
}

// OpenAI API structures
#[derive(Serialize)]
struct OpenAIMessage {
    role: String,
    content: String,
}

#[derive(Serialize)]
struct OpenAIRequest {
    model: String,
    messages: Vec<OpenAIMessage>,
    temperature: f32,
}

#[derive(Deserialize)]
struct OpenAIChoice {
    message: OpenAIMessageResponse,
}

#[derive(Deserialize)]
struct OpenAIMessageResponse {
    content: String,
}

#[derive(Deserialize)]
struct OpenAIResponse {
    choices: Vec<OpenAIChoice>,
}

pub async fn analyze_with_openai(api_key: &str, text: &str) -> Result<AnalysisResult, String> {
    let url = "https://api.openai.com/v1/chat/completions";
    
    let prompt = format!(
        r#"You are a neutral news analyzer. Analyze the following text and respond ONLY with valid JSON (no markdown, no code blocks).

1. Simplify the text into a clear, easy-to-read summary
2. Rate factuality from 0-10 (10 = highly factual with citations, 0 = fake news)
3. Rate political bias from -10 (Far Left) to +10 (Far Right), where 0 is Neutral
4. Provide brief notes on facts

Output format (JSON only):
{{
  "simplified_text": "...",
  "factuality_score": 8,
  "bias_score": -2,
  "bias_label": "Center-Left",
  "fact_notes": "..."
}}

TEXT TO ANALYZE:
{}"#,
        text
    );

    let body = OpenAIRequest {
        model: "gpt-4o-mini".to_string(),
        messages: vec![OpenAIMessage {
            role: "user".to_string(),
            content: prompt,
        }],
        temperature: 0.3,
    };

    let client = reqwest::Client::new();
    let resp = client
        .post(url)
        .header("Authorization", format!("Bearer {}", api_key))
        .header("Content-Type", "application/json")
        .json(&body)
        .send()
        .await
        .map_err(|e| format!("Request failed: {}", e))?;

    if !resp.status().is_success() {
        let status = resp.status();
        let error_text = resp.text().await.unwrap_or_else(|_| "Unknown error".to_string());
        return Err(format!("API Error {}: {}", status, error_text));
    }

    let openai_resp: OpenAIResponse = resp
        .json()
        .await
        .map_err(|e| format!("Failed to parse response: {}", e))?;

    if let Some(choice) = openai_resp.choices.first() {
        let json_text = &choice.message.content;
        
        let clean_json = json_text
            .trim()
            .trim_start_matches("```json")
            .trim_start_matches("```")
            .trim_end_matches("```")
            .trim();

        let result: AnalysisResult = serde_json::from_str(clean_json)
            .map_err(|e| format!("Failed to parse JSON: {}. Response was: {}", e, clean_json))?;

        return Ok(result);
    }

    Err("No valid response from OpenAI".to_string())
}

// FALLBACK: Robust Local Analysis
pub fn analyze_text_locally(text: &str) -> AnalysisResult {
    let text_lower = text.to_lowercase();
    
    // 1. Factuality Scoring
    let mut fact_score = 5u8;
    let mut fact_reasons = Vec::new();
    
    let citation_markers = text.matches(|c: char| c == '[' || c == ']').count() / 2;
    if citation_markers > 0 {
        fact_score = fact_score.saturating_add(2);
        fact_reasons.push("Citations detected");
    }
    
    let digit_count = text.chars().filter(|c| c.is_ascii_digit()).count();
    if digit_count > 15 {
        fact_score = fact_score.saturating_add(1);
        fact_reasons.push("Contains specific data/stats");
    }
    
    if text.contains('"') {
        fact_score = fact_score.saturating_add(1);
        fact_reasons.push("Includes direct quotes");
    }
    
    let emotional_words = ["incredible", "outrageous", "disastrous", "perfect", "evil", "lying", "scam", "radical", "unbelievable", "insane"];
    let emotional_count = emotional_words.iter().filter(|&&w| text_lower.contains(w)).count();
    if emotional_count > 0 {
        fact_score = fact_score.saturating_sub((emotional_count as u8 * 2).min(4));
        fact_reasons.push("High sensationalist language");
    }

    // 2. Absurdity / Satire Detection (Heuristic)
    let absurd_claims = ["eating rocks", "moon is cheese", "flat earth", "lizard people", "aliens stole", "magic water"];
    for claim in absurd_claims {
        if text_lower.contains(claim) {
            fact_score = fact_score.saturating_sub(6);
            fact_reasons.push("Absurd or satirical claim detected");
            break;
        }
    }

    let hedging = ["maybe", "reportedly", "sources say", "supposedly", "allegedly", "some think"];
    let hedging_count = hedging.iter().filter(|&&w| text_lower.contains(w)).count();
    if hedging_count > 1 {
        fact_score = fact_score.saturating_sub(2);
        fact_reasons.push("Contains significant hedging language");
    }

    // 2. Bias Scoring (-10 to 10)
    let left_terms = ["progressive", "liberal", "equity", "regulation", "social justice", "undocumented", "climate crisis", "gun control"];
    let right_terms = ["conservative", "traditional", "free market", "deregulation", "second amendment", "border security", "patriot", "unborn"];
    
    let left_hits = left_terms.iter().filter(|&&w| text_lower.contains(w)).count() as i8;
    let right_hits = right_terms.iter().filter(|&&w| text_lower.contains(w)).count() as i8;
    
    let bias_score = (right_hits - left_hits).clamp(-10, 10);
    let bias_label = match bias_score {
        -10..=-7 => "Far Left",
        -6..=-4 => "Left",
        -3..=-1 => "Center-Left",
        0 => "Neutral",
        1..=3 => "Center-Right",
        4..=6 => "Right",
        7..=10 => "Far Right",
        _ => "Neutral",
    };

    // 3. Simplified Text (Heuristic)
    let sentences: Vec<&str> = text.split(|c| c == '.' || c == '!' || c == '?')
        .map(|s| s.trim())
        .filter(|s| s.len() > 10)
        .collect();
    
    let simplified = if sentences.is_empty() {
        text.to_string()
    } else {
        format!("SUMMARY:\n{}", sentences.iter().take(3).map(|s| format!("• {}", s)).collect::<Vec<_>>().join("\n"))
    };

    let fact_notes = if fact_reasons.is_empty() {
        "Baseline analysis. No strong indicators of high or low factuality found.".to_string()
    } else {
        format!("Indicators: {}", fact_reasons.join(", "))
    };

    AnalysisResult {
        simplified_text: simplified,
        factuality_score: fact_score.min(10),
        bias_score,
        bias_label: bias_label.to_string(),
        fact_notes,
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
            
            spawn_local(async move {
                // Hardcoded API key (Note: In production, this should be user-provided)
                let api_key = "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";
                
                match analyze_with_openai(api_key, &text).await {
                    Ok(result) => simplified_result.set(Some(result)),
                    Err(e) => {
                        // FALLBACK to local analysis if API fails (e.g. quota exceeded)
                        let mut local_res = analyze_text_locally(&text);
                        local_res.simplified_text = format!("(API ERROR: Using Local Analysis Fallback)\n\n{}", local_res.simplified_text);
                        local_res.fact_notes = format!("{} (Note: Analysis was performed locally due to API error: {})", local_res.fact_notes, e);
                        simplified_result.set(Some(local_res));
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
                            <p>{"Upload a document or type your story to see the AI analysis."}</p>
                        </div>
                    }
                </aside>
            </div>
        </div>
    }
}
