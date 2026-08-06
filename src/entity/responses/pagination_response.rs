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
        limit: u32,
        data_len: usize,
        items_count: i64,
    ) -> Self {
        let safe_page = current_page.max(1);
        let safe_count = items_count.max(0);
        let items_per_page = data_len as u64;

        let number_of_pages = if limit == 0 {
            1
        } else if safe_count == 0 {
            0
        } else {
            ((safe_count as u64 + limit as u64 - 1)
                / limit as u64) as u32
        };

        Self {
            current_page: safe_page,
            number_of_pages,
            items_per_page,
            items_count: safe_count,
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