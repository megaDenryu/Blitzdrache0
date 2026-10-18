use super::{
    try_シーンを実行時形式へ格納する, try_チャンク目録を実行時形式へ格納する, try_実行時形式からカタログを読む, try_実行時形式からチャンク目録を読む, アセットの実行時形式の読み書きError, シーンデータ
};
use crate::チャンク座標;
use crate::テストツール::チャンク目録test準備::テスト用目録;

#[test]
fn チャンク目録をカタログとして読むと種別不一致になる() {
    let Ok(バイト列) = try_チャンク目録を実行時形式へ格納する(&テスト用目録()) else {
        panic!("試験用目録を格納できなかった");
    };
    assert!(matches!(try_実行時形式からカタログを読む(&バイト列), Err(アセットの実行時形式の読み書きError::アセット種別不一致 { .. })));
}

#[test]
fn シーンをチャンク目録として読むと種別不一致になる() {
    let シーン = シーンデータ::fromテストのベースカラーの画素と金属度係数(vec![10, 20, 30, 255], 0.2);
    let Ok(バイト列) = try_シーンを実行時形式へ格納する(&シーン) else {
        panic!("試験用シーンを格納できなかった");
    };
    assert!(matches!(try_実行時形式からチャンク目録を読む(&バイト列), Err(アセットの実行時形式の読み書きError::アセット種別不一致 { .. })));
}

#[test]
fn 座標が重複した内容を拒否する() {
    let 内容 = 重複内容を組み立てる();
    let Ok(バイト列) = super::try_実行時アセットを格納する(super::アセット形式版::V2, super::実行時アセットKind::チャンク目録, &内容) else {
        panic!("試験用内容を格納できなかった");
    };
    assert!(matches!(try_実行時形式からチャンク目録を読む(&バイト列), Err(アセットの実行時形式の読み書きError::チャンク目録不正(_))));
}

/// 同じ座標の項目を2件持つ版2内容を、書き出し側を経由せずに直接組み立てる。
fn 重複内容を組み立てる() -> Vec<u8> {
    let mut 内容 = Vec::new();
    内容.extend_from_slice(&256.0_f32.to_le_bytes());
    内容.extend_from_slice(&2_u32.to_le_bytes());
    for _ in 0..2 {
        内容.extend_from_slice(&チャンク座標::new(1, 2).番号を返す().to_le_bytes());
        内容.extend_from_slice(&4_u32.to_le_bytes());
        内容.extend_from_slice(b"same");
    }
    内容
}
