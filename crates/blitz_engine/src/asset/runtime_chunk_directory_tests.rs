use super::{
    runtime_scene_tests::静的シーンを作る, アセットID, アセットの実行時形式の読み書きError, try_シーンを実行時形式へ格納する, try_チャンク目録を実行時形式へ格納する, try_実行時形式からカタログを読む, try_実行時形式からチャンク目録を読む
};
use crate::streaming::チャンク目録;
use crate::チャンク座標;

#[test]
fn チャンク目録を座標順で決定的に往復する() {
    let 目録 = 試験用目録();
    let Ok(一回目) = try_チャンク目録を実行時形式へ格納する(&目録) else {
        panic!("チャンク目録を実行時形式へ格納できなかった");
    };
    let Ok(二回目) = try_チャンク目録を実行時形式へ格納する(&目録) else {
        panic!("チャンク目録を2回目の実行時形式へ格納できなかった");
    };
    assert_eq!(一回目, 二回目);
    let Ok(復元) = try_実行時形式からチャンク目録を読む(&一回目) else {
        panic!("実行時形式からチャンク目録を復元できなかった");
    };
    assert_eq!(復元.件数(), 3);
    assert_eq!(復元.一辺().f32値(), 256.0);
    let Some(アセット) = 復元.アセットを参照する(チャンク座標::new(-2, -1)) else {
        panic!("復元目録に負座標のチャンクが無かった");
    };
    assert_eq!(アセット.文字列を返す(), "chunk_x-2_z-1");
    assert!(復元.アセットを参照する(チャンク座標::new(-1, -2)).is_none());
}

#[test]
fn チャンク目録をカタログとして読むと種別不一致になる() {
    let Ok(バイト列) = try_チャンク目録を実行時形式へ格納する(&試験用目録()) else {
        panic!("試験用目録を格納できなかった");
    };
    assert!(matches!(try_実行時形式からカタログを読む(&バイト列), Err(アセットの実行時形式の読み書きError::アセット種別不一致 { .. })));
}

#[test]
fn シーンをチャンク目録として読むと種別不一致になる() {
    let シーン = 静的シーンを作る(vec![10, 20, 30, 255], 0.2);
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

fn 試験用目録() -> チャンク目録 {
    let 一辺 = crate::チャンク一辺::try_new(256.0).unwrap_or_else(|誤り| panic!("検査用チャンク一辺が不正だった: {誤り}"));
    let mut 目録 = チャンク目録::from一辺(一辺);
    for (x, z) in [(-2, -1), (0, 0), (2, 2)] {
        let Ok(アセット) = アセットID::try_new(&format!("chunk_x{x}_z{z}")) else {
            panic!("試験用IDを生成できなかった");
        };
        if let Err(誤り) = 目録.try_登録する(チャンク座標::new(x, z), アセット) {
            panic!("試験用目録へ登録できなかった: {誤り}");
        }
    }
    目録
}
