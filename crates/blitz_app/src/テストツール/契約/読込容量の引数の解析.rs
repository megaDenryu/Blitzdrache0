//! ストリーミングの読込容量の起動引数を、起動の引数の解析の境界から確かめる。零の容量を拒むことを見る。

use crate::cli::try_引数を解析する;

#[test]
fn 零の容量を拒む() {
    let 引数一覧 = ["--streaming-request-capacity".to_string(), "0".to_string()];
    assert!(try_引数を解析する(&引数一覧).is_err());
}
