use crate::{
    abstract_trait::grpc::merchant::MerchantQueryGrpcRepositoryTrait,
    domain::requests::merchant::FindAllMerchants,
    errors::RepositoryError,
    model::merchant::MerchantModel,
};
use async_trait::async_trait;
use genproto::merchant::{
    merchant_service_client::MerchantServiceClient, FindAllMerchantRequest, FindByApiKeyRequest,
    FindByIdMerchantRequest, FindByMerchantUserIdRequest, MerchantResponse, MerchantResponseDeleteAt,
};
use tonic::transport::Channel;

#[derive(Clone)]
pub struct MerchantQueryGrpcRepository {
    client: MerchantServiceClient<Channel>,
}

impl MerchantQueryGrpcRepository {
    pub fn new(channel: Channel) -> Self {
        Self {
            client: MerchantServiceClient::new(channel),
        }
    }
}

fn map_merchant(res: MerchantResponse) -> MerchantModel {
    MerchantModel {
        merchant_id: res.id,
        name: res.name,
        api_key: res.api_key,
        status: res.status,
        user_id: res.user_id,
        created_at: chrono::NaiveDateTime::parse_from_str(&res.created_at, "%Y-%m-%d %H:%M:%S").ok(),
        updated_at: chrono::NaiveDateTime::parse_from_str(&res.updated_at, "%Y-%m-%d %H:%M:%S").ok(),
        deleted_at: None,
    }
}

fn map_merchant_delete_at(res: MerchantResponseDeleteAt) -> MerchantModel {
    MerchantModel {
        merchant_id: res.id,
        name: res.name,
        api_key: res.api_key,
        status: res.status,
        user_id: res.user_id,
        created_at: chrono::NaiveDateTime::parse_from_str(&res.created_at, "%Y-%m-%d %H:%M:%S").ok(),
        updated_at: chrono::NaiveDateTime::parse_from_str(&res.updated_at, "%Y-%m-%d %H:%M:%S").ok(),
        deleted_at: res.deleted_at.and_then(|d| chrono::NaiveDateTime::parse_from_str(&d, "%Y-%m-%d %H:%M:%S").ok()),
    }
}

#[async_trait]
impl MerchantQueryGrpcRepositoryTrait for MerchantQueryGrpcRepository {
    async fn find_all(
        &self,
        request: &FindAllMerchants,
    ) -> Result<(Vec<MerchantModel>, i64), RepositoryError> {
        let mut client = self.client.clone();
        let grpc_req = FindAllMerchantRequest {
            page: request.page,
            page_size: request.page_size,
            search: request.search.clone(),
        };
        let response = client.find_all_merchant(grpc_req).await.map_err(|s| {
            if s.code() == tonic::Code::NotFound {
                RepositoryError::NotFound
            } else {
                RepositoryError::Custom(s.message().to_string())
            }
        })?;
        let inner = response.into_inner();
        let total = inner.pagination.as_ref().map(|p| p.total_items as i64).unwrap_or(0);
        let items = inner.data.into_iter().map(map_merchant).collect();
        Ok((items, total))
    }

    async fn find_active(
        &self,
        request: &FindAllMerchants,
    ) -> Result<(Vec<MerchantModel>, i64), RepositoryError> {
        let mut client = self.client.clone();
        let grpc_req = FindAllMerchantRequest {
            page: request.page,
            page_size: request.page_size,
            search: request.search.clone(),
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
        let items = inner.data.into_iter().map(map_merchant_delete_at).collect();
        Ok((items, total))
    }

    async fn find_trashed(
        &self,
        request: &FindAllMerchants,
    ) -> Result<(Vec<MerchantModel>, i64), RepositoryError> {
        let mut client = self.client.clone();
        let grpc_req = FindAllMerchantRequest {
            page: request.page,
            page_size: request.page_size,
            search: request.search.clone(),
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
        let items = inner.data.into_iter().map(map_merchant_delete_at).collect();
        Ok((items, total))
    }

    async fn find_by_id(&self, id: i32) -> Result<MerchantModel, RepositoryError> {
        let mut client = self.client.clone();
        let grpc_req = FindByIdMerchantRequest { merchant_id: id };
        let response = client.find_by_id_merchant(grpc_req).await.map_err(|s| {
            if s.code() == tonic::Code::NotFound {
                RepositoryError::NotFound
            } else {
                RepositoryError::Custom(s.message().to_string())
            }
        })?;
        let inner = response.into_inner();
        let data = inner.data.ok_or(RepositoryError::NotFound)?;
        Ok(map_merchant(data))
    }

    async fn find_by_name(&self, name: &str) -> Result<MerchantModel, RepositoryError> {
        let mut client = self.client.clone();
        let grpc_req = FindAllMerchantRequest {
            page: 1,
            page_size: 100,
            search: name.to_string(),
        };
        let response = client.find_all_merchant(grpc_req).await.map_err(|s| {
            if s.code() == tonic::Code::NotFound {
                RepositoryError::NotFound
            } else {
                RepositoryError::Custom(s.message().to_string())
            }
        })?;
        let inner = response.into_inner();
        let merchant = inner.data.into_iter()
            .map(map_merchant)
            .find(|m| m.name.to_lowercase() == name.to_lowercase())
            .ok_or(RepositoryError::NotFound)?;
        Ok(merchant)
    }

    async fn find_by_apikey(&self, api_key: &str) -> Result<MerchantModel, RepositoryError> {
        let mut client = self.client.clone();
        let grpc_req = FindByApiKeyRequest { api_key: api_key.to_string() };
        let response = client.find_by_api_key(grpc_req).await.map_err(|s| {
            if s.code() == tonic::Code::NotFound {
                RepositoryError::NotFound
            } else {
                RepositoryError::Custom(s.message().to_string())
            }
        })?;
        let inner = response.into_inner();
        let data = inner.data.ok_or(RepositoryError::NotFound)?;
        Ok(map_merchant(data))
    }

    async fn find_merchant_user_id(
        &self,
        user_id: i32,
    ) -> Result<Vec<MerchantModel>, RepositoryError> {
        let mut client = self.client.clone();
        let grpc_req = FindByMerchantUserIdRequest { user_id };
        let response = client.find_by_merchant_user_id(grpc_req).await.map_err(|s| {
            if s.code() == tonic::Code::NotFound {
                RepositoryError::NotFound
            } else {
                RepositoryError::Custom(s.message().to_string())
            }
        })?;
        let inner = response.into_inner();
        let items = inner.data.into_iter().map(map_merchant).collect();
        Ok(items)
    }
}
