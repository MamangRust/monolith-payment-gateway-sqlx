use crate::{
    abstract_trait::grpc::card::CardQueryGrpcRepositoryTrait,
    domain::requests::card::FindAllCards,
    errors::RepositoryError,
    model::card::CardModel,
};
use async_trait::async_trait;
use genproto::card::{
    card_service_client::CardServiceClient, CardResponse, CardResponseDeleteAt, FindAllCardRequest,
    FindByCardNumberRequest, FindByIdCardRequest, FindByUserIdCardRequest,
};
use tonic::transport::Channel;

#[derive(Clone)]
pub struct CardQueryGrpcRepository {
    client: CardServiceClient<Channel>,
}

impl CardQueryGrpcRepository {
    pub fn new(channel: Channel) -> Self {
        Self {
            client: CardServiceClient::new(channel),
        }
    }
}

fn map_card(res: CardResponse) -> CardModel {
    CardModel {
        card_id: res.id,
        user_id: res.user_id,
        card_number: res.card_number,
        card_type: res.card_type,
        expire_date: chrono::NaiveDate::parse_from_str(&res.expire_date, "%Y-%m-%d").unwrap_or_default(),
        cvv: res.cvv,
        card_provider: res.card_provider,
        created_at: chrono::NaiveDateTime::parse_from_str(&res.created_at, "%Y-%m-%d %H:%M:%S").ok(),
        updated_at: chrono::NaiveDateTime::parse_from_str(&res.updated_at, "%Y-%m-%d %H:%M:%S").ok(),
        deleted_at: None,
    }
}

fn map_card_delete_at(res: CardResponseDeleteAt) -> CardModel {
    CardModel {
        card_id: res.id,
        user_id: res.user_id,
        card_number: res.card_number,
        card_type: res.card_type,
        expire_date: chrono::NaiveDate::parse_from_str(&res.expire_date, "%Y-%m-%d").unwrap_or_default(),
        cvv: res.cvv,
        card_provider: res.card_provider,
        created_at: chrono::NaiveDateTime::parse_from_str(&res.created_at, "%Y-%m-%d %H:%M:%S").ok(),
        updated_at: chrono::NaiveDateTime::parse_from_str(&res.updated_at, "%Y-%m-%d %H:%M:%S").ok(),
        deleted_at: res.deleted_at.and_then(|d| chrono::NaiveDateTime::parse_from_str(&d, "%Y-%m-%d %H:%M:%S").ok()),
    }
}

#[async_trait]
impl CardQueryGrpcRepositoryTrait for CardQueryGrpcRepository {
    async fn find_all(
        &self,
        request: &FindAllCards,
    ) -> Result<(Vec<CardModel>, i64), RepositoryError> {
        let mut client = self.client.clone();
        let grpc_req = FindAllCardRequest {
            page: request.page,
            page_size: request.page_size,
            search: request.search.clone(),
        };
        let response = client.find_all_card(grpc_req).await.map_err(|s| {
            if s.code() == tonic::Code::NotFound {
                RepositoryError::NotFound
            } else {
                RepositoryError::Custom(s.message().to_string())
            }
        })?;
        let inner = response.into_inner();
        let total = inner.pagination.as_ref().map(|p| p.total_items as i64).unwrap_or(0);
        let items = inner.data.into_iter().map(map_card).collect();
        Ok((items, total))
    }

    async fn find_active(
        &self,
        request: &FindAllCards,
    ) -> Result<(Vec<CardModel>, i64), RepositoryError> {
        let mut client = self.client.clone();
        let grpc_req = FindAllCardRequest {
            page: request.page,
            page_size: request.page_size,
            search: request.search.clone(),
        };
        let response = client.find_by_active_card(grpc_req).await.map_err(|s| {
            if s.code() == tonic::Code::NotFound {
                RepositoryError::NotFound
            } else {
                RepositoryError::Custom(s.message().to_string())
            }
        })?;
        let inner = response.into_inner();
        let total = inner.pagination.as_ref().map(|p| p.total_items as i64).unwrap_or(0);
        let items = inner.data.into_iter().map(map_card_delete_at).collect();
        Ok((items, total))
    }

    async fn find_trashed(
        &self,
        request: &FindAllCards,
    ) -> Result<(Vec<CardModel>, i64), RepositoryError> {
        let mut client = self.client.clone();
        let grpc_req = FindAllCardRequest {
            page: request.page,
            page_size: request.page_size,
            search: request.search.clone(),
        };
        let response = client.find_by_trashed_card(grpc_req).await.map_err(|s| {
            if s.code() == tonic::Code::NotFound {
                RepositoryError::NotFound
            } else {
                RepositoryError::Custom(s.message().to_string())
            }
        })?;
        let inner = response.into_inner();
        let total = inner.pagination.as_ref().map(|p| p.total_items as i64).unwrap_or(0);
        let items = inner.data.into_iter().map(map_card_delete_at).collect();
        Ok((items, total))
    }

    async fn find_by_id(&self, id: i32) -> Result<CardModel, RepositoryError> {
        let mut client = self.client.clone();
        let grpc_req = FindByIdCardRequest { card_id: id };
        let response = client.find_by_id_card(grpc_req).await.map_err(|s| {
            if s.code() == tonic::Code::NotFound {
                RepositoryError::NotFound
            } else {
                RepositoryError::Custom(s.message().to_string())
            }
        })?;
        let inner = response.into_inner();
        let data = inner.data.ok_or(RepositoryError::NotFound)?;
        Ok(map_card(data))
    }

    async fn find_by_user_id(&self, user_id: i32) -> Result<CardModel, RepositoryError> {
        let mut client = self.client.clone();
        let grpc_req = FindByUserIdCardRequest { user_id };
        let response = client.find_by_user_id_card(grpc_req).await.map_err(|s| {
            if s.code() == tonic::Code::NotFound {
                RepositoryError::NotFound
            } else {
                RepositoryError::Custom(s.message().to_string())
            }
        })?;
        let inner = response.into_inner();
        let data = inner.data.ok_or(RepositoryError::NotFound)?;
        Ok(map_card(data))
    }

    async fn find_by_card(&self, card_number: &str) -> Result<CardModel, RepositoryError> {
        let mut client = self.client.clone();
        let grpc_req = FindByCardNumberRequest { card_number: card_number.to_string() };
        let response = client.find_by_card_number(grpc_req).await.map_err(|s| {
            if s.code() == tonic::Code::NotFound {
                RepositoryError::NotFound
            } else {
                RepositoryError::Custom(s.message().to_string())
            }
        })?;
        let inner = response.into_inner();
        let data = inner.data.ok_or(RepositoryError::NotFound)?;
        Ok(map_card(data))
    }
}
