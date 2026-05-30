use crate::{
    abstract_trait::grpc::role::{
        RoleQueryGrpcRepositoryTrait, UserRoleGrpcRepositoryTrait,
    },
    domain::requests::{
        role::FindAllRoles,
        user_role::{CreateUserRoleRequest, RemoveUserRoleRequest},
    },
    errors::RepositoryError,
    model::{role::RoleModel, user_role::UserRoleModel},
};
use async_trait::async_trait;
use genproto::role::{
    role_service_client::RoleServiceClient, FindAllRoleRequest, FindByIdRoleRequest,
    FindByIdUserRoleRequest, RoleResponse, RoleResponseDeleteAt,
    CreateUserRoleRequestProto, RemoveUserRoleRequestProto,
};
use tonic::transport::Channel;

#[derive(Clone)]
pub struct RoleQueryGrpcRepository {
    client: RoleServiceClient<Channel>,
}

impl RoleQueryGrpcRepository {
    pub fn new(channel: Channel) -> Self {
        Self {
            client: RoleServiceClient::new(channel),
        }
    }
}

fn map_role(res: RoleResponse) -> RoleModel {
    RoleModel {
        role_id: res.id,
        role_name: res.name,
        created_at: chrono::NaiveDateTime::parse_from_str(&res.created_at, "%Y-%m-%d %H:%M:%S").ok(),
        updated_at: chrono::NaiveDateTime::parse_from_str(&res.updated_at, "%Y-%m-%d %H:%M:%S").ok(),
        deleted_at: None,
    }
}

fn map_role_delete_at(res: RoleResponseDeleteAt) -> RoleModel {
    RoleModel {
        role_id: res.id,
        role_name: res.name,
        created_at: chrono::NaiveDateTime::parse_from_str(&res.created_at, "%Y-%m-%d %H:%M:%S").ok(),
        updated_at: chrono::NaiveDateTime::parse_from_str(&res.updated_at, "%Y-%m-%d %H:%M:%S").ok(),
        deleted_at: res.deleted_at.and_then(|d| chrono::NaiveDateTime::parse_from_str(&d, "%Y-%m-%d %H:%M:%S").ok()),
    }
}

#[async_trait]
impl RoleQueryGrpcRepositoryTrait for RoleQueryGrpcRepository {
    async fn find_all(&self, req: &FindAllRoles) -> Result<(Vec<RoleModel>, i64), RepositoryError> {
        let mut client = self.client.clone();
        let grpc_req = FindAllRoleRequest {
            page: req.page,
            page_size: req.page_size,
            search: req.search.clone(),
        };
        let response = client.find_all_role(grpc_req).await.map_err(|s| {
            if s.code() == tonic::Code::NotFound {
                RepositoryError::NotFound
            } else {
                RepositoryError::Custom(s.message().to_string())
            }
        })?;
        let inner = response.into_inner();
        let total = inner.pagination.as_ref().map(|p| p.total_items as i64).unwrap_or(0);
        let items = inner.data.into_iter().map(map_role).collect();
        Ok((items, total))
    }

    async fn find_active(
        &self,
        req: &FindAllRoles,
    ) -> Result<(Vec<RoleModel>, i64), RepositoryError> {
        let mut client = self.client.clone();
        let grpc_req = FindAllRoleRequest {
            page: req.page,
            page_size: req.page_size,
            search: req.search.clone(),
        };
        let response = client.find_by_active(grpc_req).await.map_err(|s| {
            if s.code() == tonic::Code::NotFound {
                RepositoryError::NotFound
            } else {
                RepositoryError::Custom(s.message().to_string())
            }
        })?;
        let inner = response.into_inner();
        let total = inner.pagination.as_ref().map(|p| p.total_items as i64).unwrap_or(0);
        let items = inner.data.into_iter().map(map_role_delete_at).collect();
        Ok((items, total))
    }

    async fn find_trashed(
        &self,
        req: &FindAllRoles,
    ) -> Result<(Vec<RoleModel>, i64), RepositoryError> {
        let mut client = self.client.clone();
        let grpc_req = FindAllRoleRequest {
            page: req.page,
            page_size: req.page_size,
            search: req.search.clone(),
        };
        let response = client.find_by_trashed(grpc_req).await.map_err(|s| {
            if s.code() == tonic::Code::NotFound {
                RepositoryError::NotFound
            } else {
                RepositoryError::Custom(s.message().to_string())
            }
        })?;
        let inner = response.into_inner();
        let total = inner.pagination.as_ref().map(|p| p.total_items as i64).unwrap_or(0);
        let items = inner.data.into_iter().map(map_role_delete_at).collect();
        Ok((items, total))
    }

    async fn find_by_id(&self, id: i32) -> Result<Option<RoleModel>, RepositoryError> {
        let mut client = self.client.clone();
        let grpc_req = FindByIdRoleRequest { role_id: id };
        let response = client.find_by_id_role(grpc_req).await.map_err(|s| {
            if s.code() == tonic::Code::NotFound {
                RepositoryError::NotFound
            } else {
                RepositoryError::Custom(s.message().to_string())
            }
        })?;
        let inner = response.into_inner();
        let data = inner.data.map(map_role);
        Ok(data)
    }

    async fn find_by_user_id(&self, user_id: i32) -> Result<Vec<RoleModel>, RepositoryError> {
        let mut client = self.client.clone();
        let grpc_req = FindByIdUserRoleRequest { user_id };
        let response = client.find_by_user_id(grpc_req).await.map_err(|s| {
            if s.code() == tonic::Code::NotFound {
                RepositoryError::NotFound
            } else {
                RepositoryError::Custom(s.message().to_string())
            }
        })?;
        let inner = response.into_inner();
        let items = inner.data.into_iter().map(map_role).collect();
        Ok(items)
    }

    async fn find_by_name(&self, name: &str) -> Result<Option<RoleModel>, RepositoryError> {
        let mut client = self.client.clone();
        let grpc_req = FindAllRoleRequest {
            page: 1,
            page_size: 100,
            search: name.to_string(),
        };
        let response = client.find_all_role(grpc_req).await.map_err(|s| {
            if s.code() == tonic::Code::NotFound {
                RepositoryError::NotFound
            } else {
                RepositoryError::Custom(s.message().to_string())
            }
        })?;
        let inner = response.into_inner();
        let role = inner.data.into_iter()
            .map(map_role)
            .find(|r| r.role_name.to_lowercase() == name.to_lowercase());
        Ok(role)
    }
}

#[derive(Clone)]
pub struct UserRoleGrpcRepository {
    client: RoleServiceClient<Channel>,
}

impl UserRoleGrpcRepository {
    pub fn new(channel: Channel) -> Self {
        Self {
            client: RoleServiceClient::new(channel),
        }
    }
}

#[async_trait]
impl UserRoleGrpcRepositoryTrait for UserRoleGrpcRepository {
    async fn assign_role_to_user(
        &self,
        req: &CreateUserRoleRequest,
    ) -> Result<UserRoleModel, RepositoryError> {
        let mut client = self.client.clone();
        let grpc_req = CreateUserRoleRequestProto {
            user_id: req.user_id,
            role_id: req.role_id,
        };
        let response = client.assign_role_to_user(grpc_req).await.map_err(|s| {
            if s.code() == tonic::Code::NotFound {
                RepositoryError::NotFound
            } else {
                RepositoryError::Custom(s.message().to_string())
            }
        })?;
        let inner = response.into_inner();
        let data = inner.data.ok_or_else(|| RepositoryError::Custom("No data returned".to_string()))?;
        
        let created_at = chrono::NaiveDateTime::parse_from_str(&data.created_at, "%Y-%m-%d %H:%M:%S").ok();
        let updated_at = chrono::NaiveDateTime::parse_from_str(&data.updated_at, "%Y-%m-%d %H:%M:%S").ok();

        Ok(UserRoleModel {
            user_role_id: data.user_role_id,
            user_id: data.user_id,
            role_id: data.role_id,
            created_at,
            updated_at,
            deleted_at: None,
        })
    }

    async fn remove_role_from_user(
        &self,
        req: &RemoveUserRoleRequest,
    ) -> Result<(), RepositoryError> {
        let mut client = self.client.clone();
        let grpc_req = RemoveUserRoleRequestProto {
            user_id: req.user_id,
            role_id: req.role_id,
        };
        client.remove_role_from_user(grpc_req).await.map_err(|s| {
            if s.code() == tonic::Code::NotFound {
                RepositoryError::NotFound
            } else {
                RepositoryError::Custom(s.message().to_string())
            }
        })?;
        Ok(())
    }
}
