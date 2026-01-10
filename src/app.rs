use yew::prelude::*;
use gloo_file::{File, callbacks::FileReader};
use web_sys::{HtmlInputElement, Event};
use wasm_bindgen::JsCast;
use wasm_bindgen_futures::spawn_local;
use lopdf::Document;
use scraper::{Html as ScraperHtml, Selector};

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
// COMPONENT: Results
// ==========================================

#[derive(Properties, PartialEq)]
pub struct ResultsProps {
    pub content: String,
}

#[function_component(Results)]
pub fn results(props: &ResultsProps) -> Html {
    html! {
        <div class="breaking-news">
            <span class="breaking-label">{"Breaking News"}</span>
            <h2>{"Simplified Report"}</h2>
            <div class="metrics" style="margin-bottom: 1rem; border-bottom: 1px dotted #ccc; padding-bottom: 0.5rem;">
                <span class="metric">{"Complexity: Low"}</span>
                <span style="margin: 0 0.5rem;">{"•"}</span>
                <span class="metric">{"Readability: High"}</span>
            </div>
            <p style="font-size: 1.1rem; text-align: left; white-space: pre-wrap; font-family: 'Source Sans 3', sans-serif;">{&props.content}</p>
        </div>
    }
}

// ==========================================
// COMPONENT: InputArea
// ==========================================

#[derive(Properties, PartialEq)]
pub struct InputAreaProps {
    pub on_simplify: Callback<String>,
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
                    placeholder="Type your story here or upload a document from the wire..." 
                    oninput={oninput}
                />
                <button {onclick}>{"Uncomplicate"}</button>
            </div>
        }
    }
}

// ==========================================
// COMPONENT: App (Main)
// ==========================================

#[function_component(App)]
pub fn app() -> Html {
    let simplified_text = use_state(|| None::<String>);

    let on_simplify = {
        let simplified_text = simplified_text.clone();
        Callback::from(move |text: String| {
            // Mock "uncomplicate" logic: Basic sentence extraction to simulate summary
            let sentences: Vec<&str> = text.split(|c| c == '.' || c == '!' || c == '?')
                .filter(|s| !s.trim().is_empty())
                .collect();
            
            let mut simple = String::from("HERE IS THE SIMPLIFIED BREAKDOWN:\n\n");
            for s in sentences {
                simple.push_str(&format!("• {}\n", s.trim()));
            }
            
            simplified_text.set(Some(simple));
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
                    if let Some(text) = &*simplified_text {
                        <Results content={text.clone()} />
                    } else {
                        <div class="breaking-news">
                            <span class="breaking-label">{"Status"}</span>
                            <h3>{"Waiting for Wire..."}</h3>
                            <p>{"Upload a document or type your story to see the simplified report here."}</p>
                        </div>
                    }
                </aside>
            </div>
        </div>
    }
}
