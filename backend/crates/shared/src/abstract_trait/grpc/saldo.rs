use crate::{
    domain::requests::saldo::{
        CreateSaldoRequest, FindAllSaldos, UpdateSaldoBalance, UpdateSaldoRequest,
        UpdateSaldoWithdraw,
    },
    errors::RepositoryError,
    model::saldo::SaldoModel,
};
use anyhow::Result;
use async_trait::async_trait;
use std::sync::Arc;

pub type DynSaldoQueryGrpcRepository = Arc<dyn SaldoQueryGrpcRepositoryTrait + Send + Sync>;
pub type DynSaldoCommandGrpcRepository = Arc<dyn SaldoCommandGrpcRepositoryTrait + Send + Sync>;

#[async_trait]
pub trait SaldoQueryGrpcRepositoryTrait {
    async fn find_all(
        &self,
        request: &FindAllSaldos,
    ) -> Result<(Vec<SaldoModel>, i64), RepositoryError>;
    async fn find_active(
        &self,
        request: &FindAllSaldos,
    ) -> Result<(Vec<SaldoModel>, i64), RepositoryError>;
    async fn find_trashed(
        &self,
        request: &FindAllSaldos,
    ) -> Result<(Vec<SaldoModel>, i64), RepositoryError>;
    async fn find_by_card(&self, card_number: &str) -> Result<SaldoModel, RepositoryError>;
    async fn find_by_id(&self, id: i32) -> Result<SaldoModel, RepositoryError>;
}

#[async_trait]
pub trait SaldoCommandGrpcRepositoryTrait {
    async fn create(&self, req: &CreateSaldoRequest) -> Result<SaldoModel, RepositoryError>;
    async fn update(&self, req: &UpdateSaldoRequest) -> Result<SaldoModel, RepositoryError>;
    async fn update_balance(&self, req: &UpdateSaldoBalance)
    -> Result<SaldoModel, RepositoryError>;
    async fn update_withdraw(
        &self,
        req: &UpdateSaldoWithdraw,
    ) -> Result<SaldoModel, RepositoryError>;
    async fn trash(&self, id: i32) -> Result<SaldoModel, RepositoryError>;
    async fn restore(&self, id: i32) -> Result<SaldoModel, RepositoryError>;
    async fn delete_permanent(&self, id: i32) -> Result<(), RepositoryError>;
    async fn restore_all(&self) -> Result<(), RepositoryError>;
    async fn delete_all(&self) -> Result<(), RepositoryError>;
}
