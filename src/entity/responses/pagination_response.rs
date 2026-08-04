use serde::{Deserialize, Serialize};

#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct Pagination {
    pub current_page: u32,
    pub number_of_pages: u32,
    pub items_per_page: u64,
    pub items_count: i64,
}

impl Pagination {
    pub fn new(
        current_page: u32,
        items_per_page: u64,
        items_count: i64,
    ) -> Self {
        let safe_items_per_page = items_per_page.max(1);
        let safe_items_count = items_count.max(0);

        let number_of_pages = if safe_items_count == 0 {
            0
        } else {
            ((safe_items_count as u64 + safe_items_per_page - 1)
                / safe_items_per_page) as u32
        };

        Self {
            current_page: current_page.max(1),
            number_of_pages,
            items_per_page: safe_items_per_page,
            items_count: safe_items_count,
        }
    }
}

#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct PaginationResponse<T> {
    pub pagination: Pagination,
    pub data: Vec<T>,
}

impl<T> PaginationResponse<T> {
    pub fn new(
        pagination: Pagination,
        data: Vec<T>,
    ) -> Self {
        Self {
            pagination,
            data,
        }
    }
}