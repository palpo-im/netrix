use crate::models::dto::*;
use std::sync::mpsc::Sender;
use makepad_widgets::SignalToUI;

pub struct ApiService;

impl ApiService {
    const BASE_URL: &'static str = "http://localhost:8911/api/v1";
    const USER_ID: &'static str = "1";
    
    pub fn fetch_spaces(tx: Sender<Vec<SpaceDto>>, signal: SignalToUI) {
        std::thread::spawn(move || {
            let url = format!("{}/space/byUserId/{}", Self::BASE_URL, Self::USER_ID);
            let request = reqwest::blocking::get(&url);
            
            match request {
                Ok(response) => match response.json::<Vec<SpaceDto>>() {
                    Ok(spaces) => {
                        let _ = tx.send(spaces);
                        signal.set();
                    }
                    Err(e) => {
                        println!("{}", e);
                    }
                },
                Err(e) => {
                    println!("{}", e);
                }
            }
        });
    }

    // 获取卡片详情
    pub fn fetch_card_detail(card_id: i64, tx: Sender<CardDetailDto>, signal: SignalToUI) {
        std::thread::spawn(move || {
            let url = format!("{}/card/{}/detail", Self::BASE_URL, card_id);
            
            let request = reqwest::blocking::get(&url);
            
            match request {
                Ok(response) => {
                    let status = response.status();
                    if status.is_success() {
                        match response.json::<CardDetailDto>() {
                            Ok(card_detail) => {
                                let _ = tx.send(card_detail);
                                signal.set();
                            }
                            Err(e) => {
                                println!("{}", e);
                            }
                        }
                    } else {
                        println!("{}", status);
                    }
                }
                Err(e) => {
                    println!("{}", e);
                }
            }
        });
    }
    
    pub fn create_space(title: String, tx: Sender<bool>, signal: SignalToUI) {
        std::thread::spawn(move || {
            let new_space = CreateSpaceRequest {
                title,
                user_id: Self::USER_ID.to_string(),
                canceled: Some(false),
                sort: Some(1),
                color: Some("#FFFFFF".to_string()),
                sort_by: Some("created_at".to_string()),
            };

            let client = reqwest::blocking::Client::new();
            let url = format!("{}/space", Self::BASE_URL);
            let request = client
                .post(&url)
                .header("Content-Type", "application/json")
                .json(&new_space)
                .send();

            match request {
                Ok(response) => {
                    let success = response.status().is_success();
                    let _ = tx.send(success);
                }
                Err(_) => {
                    let _ = tx.send(false);
                }
            }

            signal.set();
        });
    }
    
    pub fn update_space_title(space_id: i64, new_title: String, tx: Sender<bool>, signal: SignalToUI) {
        std::thread::spawn(move || {
            let update_space = UpdateSpaceRequest { 
                title: new_title,
                user_id: Self::USER_ID.to_string(),
            };

            let client = reqwest::blocking::Client::new();
            let url = format!("{}/space/{}", Self::BASE_URL, space_id);
            let request = client
                .put(&url)
                .header("Content-Type", "application/json")
                .json(&update_space)
                .send();

            match request {
                Ok(response) => {
                    let success = response.status().is_success();
                    let _ = tx.send(success);
                }
                Err(_) => {
                    let _ = tx.send(false);
                }
            }

            signal.set();
        });
    }
    
    pub fn create_card(space_id: i64, title: String, tx: Sender<bool>, signal: SignalToUI) {
        std::thread::spawn(move || {
            let new_card = CreateCardRequest {
                title: title.clone(),
                description: None,
                status: Some(false),
                space: SpaceReference { id: space_id },
            };

            let client = reqwest::blocking::Client::new();
            let url = format!("{}/card", Self::BASE_URL);
            let request = client
                .post(&url)
                .header("Content-Type", "application/json")
                .json(&new_card)
                .send();

            match request {
                Ok(response) => {
                    let status = response.status();
                    
                    if status.is_success() {
                        if let Ok(response_text) = response.text() {
                        }
                        let _ = tx.send(true);
                    } else {
                        println!("{}", status);
                        let _ = tx.send(false);
                    }
                }
                Err(e) => {
                    println!("{}", e);
                    let _ = tx.send(false);
                }
            }

            signal.set();
        });
    }
    
    pub fn update_card_title(card_id: i64, new_title: String, tx: Sender<bool>, signal: SignalToUI) {
        std::thread::spawn(move || {
            let update_card = UpdateCardRequest {
                title: new_title,
                description: None,
                status: Some(false),
            };

            let client = reqwest::blocking::Client::new();
            let url = format!("{}/card/{}", Self::BASE_URL, card_id);
            let request = client
                .put(&url)
                .header("Content-Type", "application/json")
                .json(&update_card)
                .send();

            match request {
                Ok(response) => {
                    let success = response.status().is_success();
                    let _ = tx.send(success);
                }
                Err(_) => {
                    let _ = tx.send(false);
                }
            }

            signal.set();
        });
    }
    
    pub fn update_card_description(
        card_id: i64, 
        title: String, 
        new_description: String, 
        status: Option<bool>, 
        tx: Sender<bool>, 
        signal: SignalToUI
    ) {
        std::thread::spawn(move || {
            let update_card = UpdateCardRequest {
                title, 
                description: Some(new_description),
                status, 
            };

            let client = reqwest::blocking::Client::new();
            let url = format!("{}/card/{}", Self::BASE_URL, card_id);
            
            let request = client
                .put(&url)
                .header("Content-Type", "application/json")
                .json(&update_card)
                .send();

            match request {
                Ok(response) => {
                    let status = response.status();
                    let success = status.is_success();
                    let _ = tx.send(success);
                }
                Err(e) => {
                    let _ = tx.send(false);
                }
            }

            signal.set();
        });
    }
    
    pub fn delete_card(card_id: i64, tx: Sender<bool>, signal: SignalToUI) {
        std::thread::spawn(move || {
            let client = reqwest::blocking::Client::new();
            let url = format!("{}/card/{}", Self::BASE_URL, card_id);
            let request = client.delete(&url).send();

            match request {
                Ok(response) => {
                    let success = response.status().is_success();
                    let _ = tx.send(success);
                }
                Err(_) => {
                    let _ = tx.send(false);
                }
            }

            signal.set();
        });
    }
    
    pub fn fetch_all_tags(tx: Sender<Vec<TagDto>>, signal: SignalToUI) {
        std::thread::spawn(move || {
            let url = format!("{}/tag", Self::BASE_URL);
            
            let request = reqwest::blocking::get(&url);
            
            match request {
                Ok(response) => {
                    let status = response.status();
                    
                    if status.is_success() {
                        match response.json::<Vec<TagDto>>() {
                            Ok(tags) => {
                                let _ = tx.send(tags);
                                signal.set();
                            }
                            Err(e) => {
                            }
                        }
                    } 
                }
                Err(e) => {
                }
            }
        });
    }
    
    pub fn update_card_tags(card_id: i64, title: String, description: Option<String>, status: Option<bool>, tags: Vec<TagDto>, tx: Sender<bool>, signal: SignalToUI) {
        std::thread::spawn(move || {
            let update_request = UpdateCardTagsRequest {
                title,
                description,
                status,
                tags,
            };
            

            let client = reqwest::blocking::Client::new();
            let url = format!("{}/card/{}", Self::BASE_URL, card_id);
            let request = client
                .put(&url)
                .header("Content-Type", "application/json")
                .json(&update_request)
                .send();

            match request {
                Ok(response) => {
                    let status = response.status();
                    
                    if status.is_success() {
                        let _ = tx.send(true);
                    } else {
                        let _ = tx.send(false);
                    }
                }
                Err(e) => {
                    let _ = tx.send(false);
                }
            }

            signal.set();
        });
    }
    
    pub fn create_tag(title: String, tx: Sender<bool>, signal: SignalToUI) {
        std::thread::spawn(move || {
            let colors = vec![
                "#9FE7B4FF", "#61BD4FFF", "#FF6B6BFF", "#4ECDC4FF", 
                "#45B7D1FF", "#FFA07AFF", "#FFD93DFF", "#6BCF7FFF",
                "#FF8A80FF", "#81C784FF", "#64B5F6FF", "#FFB74DFF"
            ];
            let color = colors[title.len() % colors.len()].to_string();

            let create_request = CreateTagRequest {
                title: title.clone(),
                color,
            };
            
            let client = reqwest::blocking::Client::new();
            let url = format!("{}/tag", Self::BASE_URL);
            let request = client
                .post(&url)
                .header("Content-Type", "application/json")
                .json(&create_request)
                .send();

            match request {
                Ok(response) => {
                    let status = response.status();
                    
                    if status.is_success() {
                        let _ = tx.send(true);
                    } else {
                        let _ = tx.send(false);
                    }
                }
                Err(e) => {
                    let _ = tx.send(false);
                }
            }

            signal.set();
        });
    }
    
    pub fn create_todo(card_id: i64, title: String, tx: Sender<bool>, signal: SignalToUI) {
        std::thread::spawn(move || {
            let create_request = CreateTodoRequest {
                title: title.clone(),
                user_id: Self::USER_ID.to_string(),
                parent_id: None,
                end_time: None,
                card: CardReference { id: card_id },
            };
            

            let client = reqwest::blocking::Client::new();
            let url = format!("{}/todo", Self::BASE_URL);
            let request = client
                .post(&url)
                .header("Content-Type", "application/json")
                .json(&create_request)
                .send();

            match request {
                Ok(response) => {
                    let status = response.status();
                 
                    if status.is_success() {
                        let _ = tx.send(true);
                    } else {
                        let _ = tx.send(false);
                    }
                }
                Err(e) => {
                    let _ = tx.send(false);
                }
            }

            signal.set();
        });
    }
    
    pub fn update_todo(todo_id: i64, title: String, tx: Sender<bool>, signal: SignalToUI) {
        std::thread::spawn(move || {
            let update_request = UpdateTodoRequest {
                title,
                user_id: Self::USER_ID.to_string(),
                parent_id: None,
                end_time: None,
            };
            

            let client = reqwest::blocking::Client::new();
            let url = format!("{}/todo/{}", Self::BASE_URL, todo_id);
            let request = client
                .put(&url)
                .header("Content-Type", "application/json")
                .json(&update_request)
                .send();

            match request {
                Ok(response) => {
                    let status = response.status();
                    
                    if status.is_success() {
                        let _ = tx.send(true);
                    } else {
                        let _ = tx.send(false);
                    }
                }
                Err(e) => {
                    let _ = tx.send(false);
                }
            }

            signal.set();
        });
    }
    
    pub fn delete_todo(todo_id: i64, tx: Sender<bool>, signal: SignalToUI) {
        std::thread::spawn(move || {

            let client = reqwest::blocking::Client::new();
            let url = format!("{}/todo/{}", Self::BASE_URL, todo_id);
            let request = client.delete(&url).send();

            match request {
                Ok(response) => {
                    let status = response.status();
                    
                    if status.is_success() {
                        let _ = tx.send(true);
                    } else {
                        let _ = tx.send(false);
                    }
                }
                Err(e) => {
                    let _ = tx.send(false);
                }
            }

            signal.set();
        });
    }
    
    pub fn create_active(card_id: i64, title: String, tx: Sender<bool>, signal: SignalToUI) {
        std::thread::spawn(move || {
            let create_request = CreateActiveRequest {
                title: title.clone(),
                user_id: Self::USER_ID.to_string(),
                start_time: Some(chrono::Utc::now().format("%Y-%m-%dT%H:%M:%S").to_string()),
                card: CardReference { id: card_id },
            };
            

            let client = reqwest::blocking::Client::new();
            let url = format!("{}/active", Self::BASE_URL);
            let request = client
                .post(&url)
                .header("Content-Type", "application/json")
                .json(&create_request)
                .send();

            match request {
                Ok(response) => {
                    let status = response.status();
                    
                    if status.is_success() {
                        let _ = tx.send(true);
                    } else {
                        let _ = tx.send(false);
                    }
                }
                Err(e) => {
                    let _ = tx.send(false);
                }
            }

            signal.set();
        });
    }
    
    pub fn delete_active(active_id: i64, tx: Sender<bool>, signal: SignalToUI) {
        std::thread::spawn(move || {

            let client = reqwest::blocking::Client::new();
            let url = format!("{}/active/{}", Self::BASE_URL, active_id);
            let request = client.delete(&url).send();

            match request {
                Ok(response) => {
                    let status = response.status();
                    
                    if status.is_success() {
                        let _ = tx.send(true);
                    } else {
                        let _ = tx.send(false);
                    }
                }
                Err(e) => {
                    let _ = tx.send(false);
                }
            }

            signal.set();
        });
    }
}