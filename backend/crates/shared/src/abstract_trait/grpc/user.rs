use crate::{
    domain::requests::user::{CreateUserRequest, UpdateUserRequest, FindAllUserRequest},
    errors::RepositoryError,
    model::user::UserModel,
};
use anyhow::Result;
use async_trait::async_trait;
use std::sync::Arc;

pub type DynUserQueryGrpcRepository = Arc<dyn UserQueryGrpcRepositoryTrait + Send + Sync>;
pub type DynUserCommandGrpcRepository = Arc<dyn UserCommandGrpcRepositoryTrait + Send + Sync>;

#[async_trait]
pub trait UserQueryGrpcRepositoryTrait {
    async fn find_all(
        &self,
        req: FindAllUserRequest,
    ) -> Result<(Vec<UserModel>, i64), RepositoryError>;

    async fn find_by_active(
        &self,
        req: FindAllUserRequest,
    ) -> Result<(Vec<UserModel>, i64), RepositoryError>;

    async fn find_by_trashed(
        &self,
        req: FindAllUserRequest,
    ) -> Result<(Vec<UserModel>, i64), RepositoryError>;

    async fn find_by_id(&self, user_id: i32) -> Result<UserModel, RepositoryError>;

    async fn find_by_email(&self, email: String) -> Result<Option<UserModel>, RepositoryError>;
}

#[async_trait]
pub trait UserCommandGrpcRepositoryTrait {
    async fn create(&self, req: &CreateUserRequest) -> Result<UserModel, RepositoryError>;
    async fn update(&self, req: &UpdateUserRequest) -> Result<UserModel, RepositoryError>;
    async fn trashed(&self, user_id: i32) -> Result<UserModel, RepositoryError>;
    async fn restore(&self, user_id: i32) -> Result<UserModel, RepositoryError>;
    async fn delete_permanent(&self, user_id: i32) -> Result<bool, RepositoryError>;
    async fn restore_all(&self) -> Result<bool, RepositoryError>;
    async fn delete_all(&self) -> Result<bool, RepositoryError>;
}
