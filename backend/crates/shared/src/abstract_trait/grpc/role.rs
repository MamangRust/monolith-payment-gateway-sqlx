use crate::{
    domain::requests::{
        role::FindAllRoles,
        user_role::{CreateUserRoleRequest, RemoveUserRoleRequest},
    },
    errors::RepositoryError,
    model::{role::RoleModel, user_role::UserRoleModel},
};
use anyhow::Result;
use async_trait::async_trait;
use std::sync::Arc;

pub type DynRoleQueryGrpcRepository = Arc<dyn RoleQueryGrpcRepositoryTrait + Send + Sync>;
pub type DynUserRoleGrpcRepository = Arc<dyn UserRoleGrpcRepositoryTrait + Send + Sync>;

#[async_trait]
pub trait RoleQueryGrpcRepositoryTrait {
    async fn find_all(&self, req: &FindAllRoles) -> Result<(Vec<RoleModel>, i64), RepositoryError>;
    async fn find_active(
        &self,
        req: &FindAllRoles,
    ) -> Result<(Vec<RoleModel>, i64), RepositoryError>;
    async fn find_trashed(
        &self,
        req: &FindAllRoles,
    ) -> Result<(Vec<RoleModel>, i64), RepositoryError>;
    async fn find_by_id(&self, id: i32) -> Result<Option<RoleModel>, RepositoryError>;
    async fn find_by_user_id(&self, user_id: i32) -> Result<Vec<RoleModel>, RepositoryError>;
    async fn find_by_name(&self, name: &str) -> Result<Option<RoleModel>, RepositoryError>;
}

#[async_trait]
pub trait UserRoleGrpcRepositoryTrait {
    async fn assign_role_to_user(
        &self,
        req: &CreateUserRoleRequest,
    ) -> Result<UserRoleModel, RepositoryError>;
    async fn remove_role_from_user(
        &self,
        req: &RemoveUserRoleRequest,
    ) -> Result<(), RepositoryError>;
}
