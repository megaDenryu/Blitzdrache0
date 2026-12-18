//! @see @purpose カタログの読み取りが、壊れた内容を型付きエラーで拒むことの往復の回帰テスト。
//!
//! 参照: `_doc/設計/エンジンのAPI/blitz_engineのAPI_世界.md`「2.3 読み取りが拒むもの」

use crate::{
    try_カタログを実行時形式へ格納する, try_実行時アセットを格納する, try_実行時形式からカタログを読む, アセットの実行時形式の読み書きError, アセット形式のバージョン, ファイルに書くカタログ, 世界の乱数の種, 世界の生成器のバージョン, 世界の由来,
    実行時アセットKind,
};
use crate::{カタログ内容の読み書きError, バイト列の読み書きError};

/// @explain 版1のカタログの項目を1件書く。
fn 項目を書く(出力: &mut Vec<u8>, id: &[u8]) {
    let Ok(id長) = u32::try_from(id.len()) else {
        panic!("テスト用IDが長すぎる");
    };
    出力.extend_from_slice(&id長.to_le_bytes());
    出力.extend_from_slice(id);
    出力.extend_from_slice(&1_u32.to_le_bytes());
    出力.push(b'x');
    出力.extend_from_slice(&0_u32.to_le_bytes());
    出力.extend_from_slice(&[0; 24]);
}

fn カタログを版1で格納する(内容: &[u8]) -> Vec<u8> {
    match try_実行時アセットを格納する(アセット形式のバージョン::V1, 実行時アセットKind::カタログ, 内容) {
        Ok(バイト列) => バイト列,
        Err(エラー) => panic!("テスト用カタログを格納できなかった: {エラー}"),
    }
}

#[test]
fn 生成器のバージョンが0の世界の由来のカタログ読み取りはエラーになる() {
    let mut カタログ = ファイルに書くカタログ::empty();
    let Ok(生成器のバージョン) = 世界の生成器のバージョン::try_new(1) else {
        panic!("テスト用の世界の生成器のバージョンを作れなかった");
    };
    カタログ.set世界の由来(世界の由来::種から生成した {
        乱数の種: 世界の乱数の種::new(1),
        生成器のバージョン,
    });
    let Ok(mut バイト列) = try_カタログを実行時形式へ格納する(&カタログ) else {
        panic!("カタログを格納できなかった");
    };
    バイト列[32..36].copy_from_slice(&0_u32.to_le_bytes());
    assert!(matches!(
        try_実行時形式からカタログを読む(&バイト列),
        Err(アセットの実行時形式の読み書きError::カタログ内容(カタログ内容の読み書きError::世界の由来が不正("生成器のバージョンが0")))
    ));
}

#[test]
fn カタログの読み取りはアセットidの重複を拒む() {
    let mut 内容 = 2_u32.to_le_bytes().to_vec();
    項目を書く(&mut 内容, b"fox");
    項目を書く(&mut 内容, b"fox");
    assert!(matches!(
        try_実行時形式からカタログを読む(&カタログを版1で格納する(&内容)),
        Err(アセットの実行時形式の読み書きError::カタログ内容(カタログ内容の読み書きError::カタログID重複))
    ));
}

#[test]
fn カタログの読み取りはutf8として読めないアセットidを拒む() {
    let mut 内容 = 1_u32.to_le_bytes().to_vec();
    項目を書く(&mut 内容, &[0xff]);
    assert!(matches!(
        try_実行時形式からカタログを読む(&カタログを版1で格納する(&内容)),
        Err(アセットの実行時形式の読み書きError::カタログ内容(カタログ内容の読み書きError::バイト列(バイト列の読み書きError::不正な文字列)))
    ));
}

#[test]
fn カタログの読み取りは残りのバイト数より多い件数を確保の前に拒む() {
    assert!(matches!(
        try_実行時形式からカタログを読む(&カタログを版1で格納する(&u32::MAX.to_le_bytes())),
        Err(アセットの実行時形式の読み書きError::カタログ内容(
            カタログ内容の読み書きError::バイト列(バイト列の読み書きError::件数過大 { .. })
        ))
    ));
}
