use crate::{
    abstract_trait::grpc::user::{
        UserCommandGrpcRepositoryTrait, UserQueryGrpcRepositoryTrait,
    },
    domain::requests::user::{
        CreateUserRequest as DomainCreateUserRequest, FindAllUserRequest,
        UpdateUserRequest as DomainUpdateUserRequest,
    },
    errors::RepositoryError,
    model::user::UserModel,
};
use async_trait::async_trait;
use genproto::user::{
    user_service_client::UserServiceClient, CreateUserRequest, FindAllUserRequest as ProtoFindAllUserRequest,
    FindByIdUserRequest, UpdateUserRequest, UserResponse, UserResponseDeleteAt,
};
use tonic::transport::Channel;

#[derive(Clone)]
pub struct UserQueryGrpcRepository {
    client: UserServiceClient<Channel>,
}

impl UserQueryGrpcRepository {
    pub fn new(channel: Channel) -> Self {
        Self {
            client: UserServiceClient::new(channel),
        }
    }
}

fn map_user(res: UserResponse) -> UserModel {
    UserModel {
        user_id: res.id,
        firstname: res.firstname,
        lastname: res.lastname,
        email: res.email,
        password: "".to_string(),
        created_at: chrono::NaiveDateTime::parse_from_str(&res.created_at, "%Y-%m-%d %H:%M:%S").ok(),
        updated_at: chrono::NaiveDateTime::parse_from_str(&res.updated_at, "%Y-%m-%d %H:%M:%S").ok(),
        deleted_at: None,
    }
}

fn map_user_delete_at(res: UserResponseDeleteAt) -> UserModel {
    UserModel {
        user_id: res.id,
        firstname: res.firstname,
        lastname: res.lastname,
        email: res.email,
        password: "".to_string(),
        created_at: chrono::NaiveDateTime::parse_from_str(&res.created_at, "%Y-%m-%d %H:%M:%S").ok(),
        updated_at: chrono::NaiveDateTime::parse_from_str(&res.updated_at, "%Y-%m-%d %H:%M:%S").ok(),
        deleted_at: res.deleted_at.and_then(|d| chrono::NaiveDateTime::parse_from_str(&d, "%Y-%m-%d %H:%M:%S").ok()),
    }
}

#[async_trait]
impl UserQueryGrpcRepositoryTrait for UserQueryGrpcRepository {
    async fn find_all(
        &self,
        req: FindAllUserRequest,
    ) -> Result<(Vec<UserModel>, i64), RepositoryError> {
        let mut client = self.client.clone();
        let grpc_req = ProtoFindAllUserRequest {
            page: req.page,
            page_size: req.page_size,
            search: req.search.clone(),
        };
        let response = client.find_all(grpc_req).await.map_err(|s| {
            if s.code() == tonic::Code::NotFound {
                RepositoryError::NotFound
            } else {
                RepositoryError::Custom(s.message().to_string())
            }
        })?;
        let inner = response.into_inner();
        let total = inner.pagination.as_ref().map(|p| p.total_items as i64).unwrap_or(0);
        let items = inner.data.into_iter().map(map_user).collect();
        Ok((items, total))
    }

    async fn find_by_active(
        &self,
        req: FindAllUserRequest,
    ) -> Result<(Vec<UserModel>, i64), RepositoryError> {
        let mut client = self.client.clone();
        let grpc_req = ProtoFindAllUserRequest {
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
        let items = inner.data.into_iter().map(map_user_delete_at).collect();
        Ok((items, total))
    }

    async fn find_by_trashed(
        &self,
        req: FindAllUserRequest,
    ) -> Result<(Vec<UserModel>, i64), RepositoryError> {
        let mut client = self.client.clone();
        let grpc_req = ProtoFindAllUserRequest {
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
        let items = inner.data.into_iter().map(map_user_delete_at).collect();
        Ok((items, total))
    }

    async fn find_by_id(&self, user_id: i32) -> Result<UserModel, RepositoryError> {
        let mut client = self.client.clone();
        let grpc_req = FindByIdUserRequest { id: user_id };
        let response = client.find_by_id(grpc_req).await.map_err(|s| {
            if s.code() == tonic::Code::NotFound {
                RepositoryError::NotFound
            } else {
                RepositoryError::Custom(s.message().to_string())
            }
        })?;
        let inner = response.into_inner();
        let data = inner.data.ok_or(RepositoryError::NotFound)?;
        Ok(map_user(data))
    }

    async fn find_by_email(&self, email: String) -> Result<Option<UserModel>, RepositoryError> {
        let mut client = self.client.clone();
        let grpc_req = ProtoFindAllUserRequest {
            page: 1,
            page_size: 100,
            search: email.clone(),
        };
        let response = client.find_all(grpc_req).await.map_err(|s| {
            if s.code() == tonic::Code::NotFound {
                RepositoryError::NotFound
            } else {
                RepositoryError::Custom(s.message().to_string())
            }
        })?;
        let inner = response.into_inner();
        let user = inner.data.into_iter()
            .map(map_user)
            .find(|u| u.email.to_lowercase() == email.to_lowercase());
        Ok(user)
    }
}

#[derive(Clone)]
pub struct UserCommandGrpcRepository {
    client: UserServiceClient<Channel>,
}

impl UserCommandGrpcRepository {
    pub fn new(channel: Channel) -> Self {
        Self {
            client: UserServiceClient::new(channel),
        }
    }
}

#[async_trait]
impl UserCommandGrpcRepositoryTrait for UserCommandGrpcRepository {
    async fn create(&self, req: &DomainCreateUserRequest) -> Result<UserModel, RepositoryError> {
        let mut client = self.client.clone();
        let grpc_req = CreateUserRequest {
            firstname: req.firstname.clone(),
            lastname: req.lastname.clone(),
            email: req.email.clone(),
            password: req.password.clone(),
            confirm_password: req.confirm_password.clone(),
        };
        let response = client.create(grpc_req).await.map_err(|s| {
            if s.code() == tonic::Code::NotFound {
                RepositoryError::NotFound
            } else {
                RepositoryError::Custom(s.message().to_string())
            }
        })?;
        let inner = response.into_inner();
        let data = inner.data.ok_or(RepositoryError::NotFound)?;
        Ok(map_user(data))
    }

    async fn update(&self, req: &DomainUpdateUserRequest) -> Result<UserModel, RepositoryError> {
        let mut client = self.client.clone();
        let grpc_req = UpdateUserRequest {
            id: req.id.unwrap_or(0),
            firstname: req.firstname.clone().unwrap_or_default(),
            lastname: req.lastname.clone().unwrap_or_default(),
            email: req.email.clone().unwrap_or_default(),
            password: req.password.clone(),
            confirm_password: req.confirm_password.clone(),
        };
        let response = client.update(grpc_req).await.map_err(|s| {
            if s.code() == tonic::Code::NotFound {
                RepositoryError::NotFound
            } else {
                RepositoryError::Custom(s.message().to_string())
            }
        })?;
        let inner = response.into_inner();
        let data = inner.data.ok_or(RepositoryError::NotFound)?;
        Ok(map_user(data))
    }

    async fn trashed(&self, user_id: i32) -> Result<UserModel, RepositoryError> {
        let mut client = self.client.clone();
        let grpc_req = FindByIdUserRequest { id: user_id };
        let response = client.trashed_user(grpc_req).await.map_err(|s| {
            if s.code() == tonic::Code::NotFound {
                RepositoryError::NotFound
            } else {
                RepositoryError::Custom(s.message().to_string())
            }
        })?;
        let inner = response.into_inner();
        let data = inner.data.ok_or(RepositoryError::NotFound)?;
        Ok(map_user_delete_at(data))
    }

    async fn restore(&self, user_id: i32) -> Result<UserModel, RepositoryError> {
        let mut client = self.client.clone();
        let grpc_req = FindByIdUserRequest { id: user_id };
        let response = client.restore_user(grpc_req).await.map_err(|s| {
            if s.code() == tonic::Code::NotFound {
                RepositoryError::NotFound
            } else {
                RepositoryError::Custom(s.message().to_string())
            }
        })?;
        let inner = response.into_inner();
        let data = inner.data.ok_or(RepositoryError::NotFound)?;
        Ok(map_user_delete_at(data))
    }

    async fn delete_permanent(&self, user_id: i32) -> Result<bool, RepositoryError> {
        let mut client = self.client.clone();
        let grpc_req = FindByIdUserRequest { id: user_id };
        let response = client.delete_user_permanent(grpc_req).await.map_err(|s| {
            if s.code() == tonic::Code::NotFound {
                RepositoryError::NotFound
            } else {
                RepositoryError::Custom(s.message().to_string())
            }
        })?;
        let inner = response.into_inner();
        Ok(inner.status == "success")
    }

    async fn restore_all(&self) -> Result<bool, RepositoryError> {
        let mut client = self.client.clone();
        let response = client.restore_all_user(()).await.map_err(|s| {
            if s.code() == tonic::Code::NotFound {
                RepositoryError::NotFound
            } else {
                RepositoryError::Custom(s.message().to_string())
            }
        })?;
        let inner = response.into_inner();
        Ok(inner.status == "success")
    }

    async fn delete_all(&self) -> Result<bool, RepositoryError> {
        let mut client = self.client.clone();
        let response = client.delete_all_user_permanent(()).await.map_err(|s| {
            if s.code() == tonic::Code::NotFound {
                RepositoryError::NotFound
            } else {
                RepositoryError::Custom(s.message().to_string())
            }
        })?;
        let inner = response.into_inner();
        Ok(inner.status == "success")
    }
}
