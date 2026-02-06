/// This file defines the structure of the Auth module's database tables.
/// In a SQLx-first workflow, this serves as a reference for our CRUD operations.

#[allow(dead_code)]
pub mod users {
    pub const TABLE: &str = "users";

    #[allow(dead_code)]
    pub mod columns {
        pub const ID: &str = "id";
        pub const PUBKEY: &str = "pubkey";
        pub const ROLE: &str = "role";
        pub const CREATED_AT: &str = "created_at";
        pub const LAST_LOGIN: &str = "last_login";
    }
}

/* 
  To "Auto-Generate" SQL from Rust, we would typically use a tool like SeaORM. 
  Since we are using SQLx, our source of truth for the database is in:
  migrations/20260205000000_create_users_table.sql
*/
