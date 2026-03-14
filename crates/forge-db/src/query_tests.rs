#[cfg(test)]
mod tests {
    use crate::query::{QueryBuilder, QueryResult};

    #[test]
    fn test_query_result() {
        let result: QueryResult<i32> = QueryResult::new(vec![1, 2, 3]);
        assert_eq!(result.affected_count, 3);
    }

    #[test]
    fn test_query_result_single() {
        let result: QueryResult<i32> = QueryResult::new(vec![42]);
        assert_eq!(result.single(), Some(42));

        let empty: QueryResult<i32> = QueryResult::new(vec![]);
        assert_eq!(empty.single(), None);
    }
}
