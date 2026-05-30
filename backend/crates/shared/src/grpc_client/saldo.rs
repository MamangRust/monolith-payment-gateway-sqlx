use crate::{
    abstract_trait::grpc::saldo::{
        SaldoCommandGrpcRepositoryTrait, SaldoQueryGrpcRepositoryTrait,
    },
    domain::requests::saldo::{
        CreateSaldoRequest as DomainCreateSaldoRequest, FindAllSaldos, UpdateSaldoBalance,
        UpdateSaldoRequest as DomainUpdateSaldoRequest, UpdateSaldoWithdraw,
    },
    errors::RepositoryError,
    model::saldo::SaldoModel,
};
use async_trait::async_trait;
use genproto::saldo::{
    saldo_service_client::SaldoServiceClient, CreateSaldoRequest, FindAllSaldoRequest,
    FindByIdSaldoRequest, UpdateSaldoRequest, SaldoResponse, SaldoResponseDeleteAt,
};
use genproto::card::FindByCardNumberRequest;
use tonic::transport::Channel;

#[derive(Clone)]
pub struct SaldoGrpcRepository {
    client: SaldoServiceClient<Channel>,
}

impl SaldoGrpcRepository {
    pub fn new(channel: Channel) -> Self {
        Self {
            client: SaldoServiceClient::new(channel),
        }
    }
}

fn map_saldo(res: SaldoResponse) -> SaldoModel {
    SaldoModel {
        saldo_id: res.saldo_id,
        card_number: res.card_number,
        total_balance: res.total_balance,
        withdraw_time: chrono::NaiveDateTime::parse_from_str(&res.withdraw_time, "%Y-%m-%d %H:%M:%S").ok(),
        withdraw_amount: Some(res.withdraw_amount),
        created_at: chrono::NaiveDateTime::parse_from_str(&res.created_at, "%Y-%m-%d %H:%M:%S").ok(),
        updated_at: chrono::NaiveDateTime::parse_from_str(&res.updated_at, "%Y-%m-%d %H:%M:%S").ok(),
        deleted_at: None,
    }
}

fn map_saldo_delete_at(res: SaldoResponseDeleteAt) -> SaldoModel {
    SaldoModel {
        saldo_id: res.saldo_id,
        card_number: res.card_number,
        total_balance: res.total_balance,
        withdraw_time: chrono::NaiveDateTime::parse_from_str(&res.withdraw_time, "%Y-%m-%d %H:%M:%S").ok(),
        withdraw_amount: Some(res.withdraw_amount),
        created_at: chrono::NaiveDateTime::parse_from_str(&res.created_at, "%Y-%m-%d %H:%M:%S").ok(),
        updated_at: chrono::NaiveDateTime::parse_from_str(&res.updated_at, "%Y-%m-%d %H:%M:%S").ok(),
        deleted_at: res.deleted_at.and_then(|d| chrono::NaiveDateTime::parse_from_str(&d, "%Y-%m-%d %H:%M:%S").ok()),
    }
}

#[async_trait]
impl SaldoQueryGrpcRepositoryTrait for SaldoGrpcRepository {
    async fn find_all(
        &self,
        request: &FindAllSaldos,
    ) -> Result<(Vec<SaldoModel>, i64), RepositoryError> {
        let mut client = self.client.clone();
        let grpc_req = FindAllSaldoRequest {
            page: request.page,
            page_size: request.page_size,
            search: request.search.clone(),
        };
        let response = client.find_all_saldo(grpc_req).await.map_err(|s| {
            if s.code() == tonic::Code::NotFound {
                RepositoryError::NotFound
            } else {
                RepositoryError::Custom(s.message().to_string())
            }
        })?;
        let inner = response.into_inner();
        let total = inner.pagination.as_ref().map(|p| p.total_items as i64).unwrap_or(0);
        let items = inner.data.into_iter().map(map_saldo).collect();
        Ok((items, total))
    }

    async fn find_active(
        &self,
        request: &FindAllSaldos,
    ) -> Result<(Vec<SaldoModel>, i64), RepositoryError> {
        let mut client = self.client.clone();
        let grpc_req = FindAllSaldoRequest {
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
        let items = inner.data.into_iter().map(map_saldo_delete_at).collect();
        Ok((items, total))
    }

    async fn find_trashed(
        &self,
        request: &FindAllSaldos,
    ) -> Result<(Vec<SaldoModel>, i64), RepositoryError> {
        let mut client = self.client.clone();
        let grpc_req = FindAllSaldoRequest {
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
        let items = inner.data.into_iter().map(map_saldo_delete_at).collect();
        Ok((items, total))
    }

    async fn find_by_card(&self, card_number: &str) -> Result<SaldoModel, RepositoryError> {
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
        Ok(map_saldo(data))
    }

    async fn find_by_id(&self, id: i32) -> Result<SaldoModel, RepositoryError> {
        let mut client = self.client.clone();
        let grpc_req = FindByIdSaldoRequest { saldo_id: id };
        let response = client.find_by_id_saldo(grpc_req).await.map_err(|s| {
            if s.code() == tonic::Code::NotFound {
                RepositoryError::NotFound
            } else {
                RepositoryError::Custom(s.message().to_string())
            }
        })?;
        let inner = response.into_inner();
        let data = inner.data.ok_or(RepositoryError::NotFound)?;
        Ok(map_saldo(data))
    }
}

#[async_trait]
impl SaldoCommandGrpcRepositoryTrait for SaldoGrpcRepository {
    async fn create(&self, req: &DomainCreateSaldoRequest) -> Result<SaldoModel, RepositoryError> {
        let mut client = self.client.clone();
        let grpc_req = CreateSaldoRequest {
            card_number: req.card_number.clone(),
            total_balance: req.total_balance as i32,
        };
        let response = client.create_saldo(grpc_req).await.map_err(|s| {
            if s.code() == tonic::Code::NotFound {
                RepositoryError::NotFound
            } else {
                RepositoryError::Custom(s.message().to_string())
            }
        })?;
        let inner = response.into_inner();
        let data = inner.data.ok_or(RepositoryError::NotFound)?;
        Ok(map_saldo(data))
    }

    async fn update(&self, req: &DomainUpdateSaldoRequest) -> Result<SaldoModel, RepositoryError> {
        let mut client = self.client.clone();
        let grpc_req = UpdateSaldoRequest {
            saldo_id: req.saldo_id.unwrap_or(0),
            card_number: req.card_number.clone(),
            total_balance: req.total_balance as i32,
        };
        let response = client.update_saldo(grpc_req).await.map_err(|s| {
            if s.code() == tonic::Code::NotFound {
                RepositoryError::NotFound
            } else {
                RepositoryError::Custom(s.message().to_string())
            }
        })?;
        let inner = response.into_inner();
        let data = inner.data.ok_or(RepositoryError::NotFound)?;
        Ok(map_saldo(data))
    }

    async fn update_balance(&self, req: &UpdateSaldoBalance) -> Result<SaldoModel, RepositoryError> {
        let saldo = self.find_by_card(&req.card_number).await?;
        self.update(&DomainUpdateSaldoRequest {
            saldo_id: Some(saldo.saldo_id),
            card_number: req.card_number.clone(),
            total_balance: req.total_balance,
        }).await
    }

    async fn update_withdraw(&self, req: &UpdateSaldoWithdraw) -> Result<SaldoModel, RepositoryError> {
        let saldo = self.find_by_card(&req.card_number).await?;
        self.update(&DomainUpdateSaldoRequest {
            saldo_id: Some(saldo.saldo_id),
            card_number: req.card_number.clone(),
            total_balance: req.total_balance as i64,
        }).await
    }

    async fn trash(&self, id: i32) -> Result<SaldoModel, RepositoryError> {
        let mut client = self.client.clone();
        let grpc_req = FindByIdSaldoRequest { saldo_id: id };
        let response = client.trashed_saldo(grpc_req).await.map_err(|s| {
            if s.code() == tonic::Code::NotFound {
                RepositoryError::NotFound
            } else {
                RepositoryError::Custom(s.message().to_string())
            }
        })?;
        let inner = response.into_inner();
        let data = inner.data.ok_or(RepositoryError::NotFound)?;
        Ok(map_saldo_delete_at(data))
    }

    async fn restore(&self, id: i32) -> Result<SaldoModel, RepositoryError> {
        let mut client = self.client.clone();
        let grpc_req = FindByIdSaldoRequest { saldo_id: id };
        let response = client.restore_saldo(grpc_req).await.map_err(|s| {
            if s.code() == tonic::Code::NotFound {
                RepositoryError::NotFound
            } else {
                RepositoryError::Custom(s.message().to_string())
            }
        })?;
        let inner = response.into_inner();
        let data = inner.data.ok_or(RepositoryError::NotFound)?;
        Ok(map_saldo_delete_at(data))
    }

    async fn delete_permanent(&self, id: i32) -> Result<(), RepositoryError> {
        let mut client = self.client.clone();
        let grpc_req = FindByIdSaldoRequest { saldo_id: id };
        let _response = client.delete_saldo_permanent(grpc_req).await.map_err(|s| {
            if s.code() == tonic::Code::NotFound {
                RepositoryError::NotFound
            } else {
                RepositoryError::Custom(s.message().to_string())
            }
        })?;
        Ok(())
    }

    async fn restore_all(&self) -> Result<(), RepositoryError> {
        let mut client = self.client.clone();
        let _response = client.restore_all_saldo(()).await.map_err(|s| {
            if s.code() == tonic::Code::NotFound {
                RepositoryError::NotFound
            } else {
                RepositoryError::Custom(s.message().to_string())
            }
        })?;
        Ok(())
    }

    async fn delete_all(&self) -> Result<(), RepositoryError> {
        let mut client = self.client.clone();
        let _response = client.delete_all_saldo_permanent(()).await.map_err(|s| {
            if s.code() == tonic::Code::NotFound {
                RepositoryError::NotFound
            } else {
                RepositoryError::Custom(s.message().to_string())
            }
        })?;
        Ok(())
    }
}
