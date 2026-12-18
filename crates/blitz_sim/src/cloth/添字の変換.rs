//! @explain @contract usize⇔u32の変換。`布の生成条件::try_new`が一辺粒子数を65535以下に確認済みのため、
//! この範囲内で組み立てる粒子添字は必ずu32に収まる(不変条件。失敗時はpanicで扱う。
//! 到達したらプログラムのバグである状態のため)。

pub(super) fn usizeへ(値: u32) -> usize {
    match usize::try_from(値) {
        Ok(値) => 値,
        Err(_) => panic!("このプラットフォームのusizeが32bit未満(想定外): {値}"),
    }
}

pub(super) fn u32へ(値: usize) -> u32 {
    match u32::try_from(値) {
        Ok(値) => 値,
        Err(_) => panic!("布の添字がu32の範囲を超えている(布の生成条件の確認で防がれるはずの不変条件違反): {値}"),
    }
}
