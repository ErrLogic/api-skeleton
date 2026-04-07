use std::sync::Arc;

use serde::Serialize;
use uuid::Uuid;

use crate::domain::{CreateTodoRequest, Todo, UpdateTodoRequest};
use crate::error::AppError;
use crate::repository::TodoRepository;

/// Paginated response returned by list operations.
#[derive(Debug, Serialize)]
pub struct PaginatedResult<T> {
    pub data: Vec<T>,
    pub meta: PaginationMeta,
}

#[derive(Debug, Serialize)]
pub struct PaginationMeta {
    pub total: i64,
    pub page: i64,
    pub per_page: i64,
    pub total_pages: i64,
}

#[derive(Clone)]
pub struct TodoService {
    repo: Arc<dyn TodoRepository>,
}

impl TodoService {
    pub fn new(repo: Arc<dyn TodoRepository>) -> Self {
        Self { repo }
    }

    pub async fn create(
        &self,
        req: CreateTodoRequest,
    ) -> Result<Todo, AppError> {
        req.validate()?;
        self.repo
            .create(&req.title)
            .await
            .map_err(AppError::from)
    }

    pub async fn list_paginated(
        &self,
        page: i64,
        per_page: i64,
    ) -> Result<PaginatedResult<Todo>, AppError> {
        let per_page = per_page.clamp(1, 100);
        let page = page.max(1);
        let (data, total) = self
            .repo
            .list_paginated(page, per_page)
            .await
            .map_err(AppError::from)?;
        let total_pages = (total as f64 / per_page as f64).ceil() as i64;

        Ok(PaginatedResult {
            data,
            meta: PaginationMeta {
                total,
                page,
                per_page,
                total_pages,
            },
        })
    }

    pub async fn get(&self, id: Uuid) -> Result<Todo, AppError> {
        self.repo
            .get_by_id(id)
            .await
            .map_err(AppError::from)?
            .ok_or(AppError::NotFound)
    }

    pub async fn update(
        &self,
        id: Uuid,
        req: UpdateTodoRequest,
    ) -> Result<Todo, AppError> {
        req.validate()?;
        self.repo
            .update(id, req.title.as_deref(), req.completed)
            .await
            .map_err(AppError::from)?
            .ok_or(AppError::NotFound)
    }

    pub async fn delete(&self, id: Uuid) -> Result<(), AppError> {
        let deleted = self.repo.delete(id).await.map_err(AppError::from)?;
        if !deleted {
            return Err(AppError::NotFound);
        }
        Ok(())
    }
}
