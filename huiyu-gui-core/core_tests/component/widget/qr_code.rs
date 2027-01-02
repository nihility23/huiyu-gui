#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn encodes_url_to_square_matrix() {
        let mut qr = QrCode::new(0.0, 0.0, 200.0, 200.0);
        qr.set_data("https://gitee.com/nihility123/huiyu-gui");
        assert!(qr.size > 0);
        assert_eq!(qr.matrix.len(), qr.size);
        assert!(qr.matrix.iter().all(|row| row.len() == qr.size));
    }

    #[test]
    fn empty_data_has_no_matrix() {
        let qr = QrCode::new(0.0, 0.0, 100.0, 100.0);
        assert_eq!(qr.size, 0);
        assert!(qr.matrix.is_empty());
    }
}
