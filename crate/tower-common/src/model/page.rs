use std::ops::Deref;

use serde::{Deserialize, Serialize};

#[derive(Debug, Clone, Deserialize, Serialize)]
pub struct Page<T> {
    ///current page, index start with 0
    pub page: u64,
    pub page_size: u64,
    pub total: u64,
    pub data: T,
}
impl<T> Page<T> {
    pub fn new(page: u64, page_size: u64, data: T) -> Self {
        Self {
            page,
            page_size,
            total: 0,
            data,
        }
    }
    pub fn limit(&self) -> u64 {
        self.page_size
    }
    pub fn offset(&self) -> u64 {
        self.page * self.page_size
    }
    pub fn set_total(&mut self, total: u64) {
        self.total = total;
    }
    pub fn page(&self) -> u64 {
        self.page
    }
    pub fn page_size(&self) -> u64 {
        self.page_size
    }
    pub fn total(&self) -> u64 {
        self.page_size
    }
    pub fn pages(&self) -> u64 {
        (self.total + self.page_size - 1) / self.page_size
    }
    pub fn data(&self) -> &T {
        &self.data
    }

    pub fn map<F, B>(self, map_func: F) -> Page<B>
    where
        F: FnOnce(T) -> B,
    {
        Page::new(self.page, self.page_size, map_func(self.data))
    }
}

impl<T> Deref for Page<T> {
    type Target = T;

    fn deref(&self) -> &Self::Target {
        &self.data
    }
}
