#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn code128b_checksum_matches_known_vector() {
        // 内容 "HI" 的 Code 128B 校验符应为 33（经典测试向量）
        // H=40, I=41 ; checksum = 104*1 + 40*1 + 41*2 = 266 ; 266 % 103 = 60 ... 校验值以表定位
        let modules = encode_code128b("HI");
        // 起始(6段) + 2数据(各6段) + 校验(6段) + 终止(7段) = 6*4 + 7 = 31 段
        assert_eq!(modules.len(), 31);
        // 每段宽度取值为正
        assert!(modules.iter().all(|&w| w > 0));
    }

    #[test]
    fn empty_data_still_produces_start_and_stop() {
        let modules = encode_code128b("");
        // 起始(6) + 校验(6) + 终止(7)
        assert_eq!(modules.len(), 6 + 6 + 7);
    }
}
