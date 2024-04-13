#![cfg_attr(not(debug_assertions), windows_subsystem = "windows")]
use aws_config::meta::region::RegionProviderChain;
use aws_config::BehaviorVersion;
use aws_sdk_s3;
use aws_sdk_s3::primitives::ByteStream;
use chrono::{Duration, Utc};
use dotenv::dotenv;
use jsonwebtoken::{decode, encode, Algorithm, DecodingKey, EncodingKey, Header, Validation};
use mongodb::{
    bson::{doc, Document},
    Client, Collection,
};
use serde::{Deserialize, Serialize};
use std::env;
#[allow(non_snake_case)]

const BUCKET: &str = "tunesy-dev";
const REGION: &str = "ap-south-1";

#[tauri::command]
async fn delete_user(email: String, password: String) -> Result<String, String> {
    let uri = env::var("DB_URI").map_err(|err| err.to_string())?;
    let client = Client::with_uri_str(&uri).await.unwrap();
    let database = client.database("tunesy");

    let collection: Collection<Document> = database.collection("users");
    let users = collection
        .find_one(
            doc! { "email": email.clone(), "password": password.clone() },
            None,
        )
        .await
        .unwrap();

    match users {
        Some(_) => {
            collection
                .delete_one(doc! { "email": email, "password": password }, None)
                .await
                .unwrap();
            Ok("user deleted successfully".to_string())
        }
        None => Err("user not found".to_string()),
    }
}

#[derive(Debug, Serialize, Deserialize)]
struct Claims {
    email: String,
    bucket: String,
    exp: i64,
}

#[tauri::command]
async fn verify_token(token: String) -> Result<String, String> {
    let jwt_secret = env::var("JWT_SECRET").map_err(|err| err.to_string())?;
    let token = token.trim_start_matches("Bearer ").trim().to_string();

    match decode::<Claims>(
        &token,
        &DecodingKey::from_secret(jwt_secret.as_ref()),
        &Validation::new(Algorithm::HS256),
    ) {
        Ok(_) => Ok("Token verified".to_string()),
        Err(err) => Err(format!("Token verification failed: {}", err)),
    }
}

#[tauri::command]
async fn login_user(email: String, password: String) -> Result<String, String> {
    let uri = env::var("DB_URI").map_err(|err| err.to_string())?;
    let client = Client::with_uri_str(&uri).await.unwrap();
    let database = client.database("tunesy");

    let collection: Collection<Document> = database.collection("users");
    let users = collection
        .find_one(doc! { "email": email.clone(), "password": password }, None)
        .await
        .unwrap();

    let jwt_secret = env::var("JWT_SECRET").map_err(|err| err.to_string())?;
    let expiration_time = Utc::now() + Duration::hours(1);

    let claims = Claims {
        email: email.to_owned(),
        bucket: BUCKET.to_owned(),
        exp: expiration_time.timestamp(),
    };

    let token = encode(
        &Header::new(Algorithm::HS256),
        &claims,
        &EncodingKey::from_secret(jwt_secret.as_ref()),
    )
    .unwrap();

    match users {
        Some(_) => Ok(format!("Bearer {}", token)),
        None => Err("login failed".to_string()),
    }
}

#[tauri::command]
async fn add_user(
    email: String,
    password: String,
    firstName: String,
    lastName: String,
) -> Result<String, String> {
    let uri = env::var("DB_URI").map_err(|err| err.to_string())?;
    let client = Client::with_uri_str(&uri)
        .await
        .map_err(|err| err.to_string())?;
    let database = client.database("tunesy");

    let collection: Collection<Document> = database.collection("users");
    let users = collection
        .find_one(doc! { "email": email.clone() }, None)
        .await
        .map_err(|err| err.to_string())?;

    match users {
        Some(_) => Err("email already exists".to_string()),
        None => {
            let user = doc! {
                "firstName": firstName,
                "lastName": lastName,
                "email": email,
                "password": password,
                "liked_songs": []
            };

            if let Err(err) = collection.insert_one(user, None).await {
                return Err(err.to_string());
            }
            Ok("user added successfully".to_string())
        }
    }
}

#[tauri::command]
async fn remove_tune(key: String) {
    let region = RegionProviderChain::default_provider().or_else(REGION);
    let config = aws_config::defaults(BehaviorVersion::latest())
        .region(region)
        .load()
        .await;
    let client = aws_sdk_s3::Client::new(&config);

    client
        .delete_object()
        .bucket(BUCKET)
        .key(key)
        .send()
        .await
        .expect("error while deleting object");
}

#[tauri::command]
async fn add_tune(fileContent: Vec<u8>, key: String) -> String {
    let region = RegionProviderChain::default_provider().or_else(REGION);
    let config = aws_config::defaults(BehaviorVersion::latest())
        .region(region)
        .load()
        .await;
    let client = aws_sdk_s3::Client::new(&config);

    let mut response = client
        .list_objects_v2()
        .bucket(BUCKET.to_owned())
        .max_keys(10)
        .into_paginator()
        .send();

    let mut bucket_names: Vec<String> = vec![];
    while let Some(result) = response.next().await {
        match result {
            Ok(output) => {
                for object in output.contents() {
                    bucket_names.push(object.key().unwrap().to_owned());
                }
            }
            Err(err) => {
                eprintln!("{err:?}")
            }
        }
    }

    if bucket_names.contains(&key) {
        return format!("error");
    }

    let body = ByteStream::from(fileContent);
    let response = client
        .put_object()
        .bucket(BUCKET)
        .key(key)
        .body(body)
        .send()
        .await;

    match response {
        Ok(_) => format!("success"),
        Err(_) => format!("error"),
    }
}

#[tauri::command]
async fn get_tunes() -> String {
    let region = RegionProviderChain::default_provider().or_else(REGION);
    let config = aws_config::defaults(BehaviorVersion::latest())
        .region(region)
        .load()
        .await;
    let client = aws_sdk_s3::Client::new(&config);

    let mut response = client
        .list_objects_v2()
        .bucket(BUCKET.to_owned())
        .max_keys(10)
        .into_paginator()
        .send();

    let mut bucket_names: Vec<String> = vec![];
    while let Some(result) = response.next().await {
        match result {
            Ok(output) => {
                for object in output.contents() {
                    bucket_names.push(object.key().unwrap().to_owned());
                }
            }
            Err(err) => {
                eprintln!("{err:?}")
            }
        }
    }

    format!("{:?}", bucket_names)
}

#[tokio::main]
async fn main() {
    dotenv().ok();
    tauri::Builder::default()
        .invoke_handler(tauri::generate_handler![
            get_tunes,
            add_tune,
            remove_tune,
            add_user,
            delete_user,
            login_user,
            verify_token
        ])
        .run(tauri::generate_context!())
        .expect("error while running tauri application");
}
