//! @explain @see ファイル名の雛形が鍵の中の区切り文字を拒み、鍵を入れたファイルを雛形のディレクトリの直下に置くことを確認する。
//! 参照: `_doc/設計/エンジンのAPI/blitz_fileのAPI.md`「2. 名前と作れない理由」

use crate::テストツール::パスの木test準備::{テストの木, テストディレクトリを作り直す};
use crate::{ファイル名の雛形, 名前の生成Error};

fn 期待どおりか確認する<T: PartialEq + std::fmt::Debug>(失敗: &mut Vec<String>, 行: &str, 実際: T, 期待: T) {
    if 実際 != 期待 {
        失敗.push(format!("{行}: 期待は {期待:?} で、実際は {実際:?}"));
    }
}

#[test]
fn ファイル名の雛形は鍵の中の区切り文字を拒み鍵を入れたファイルを雛形のディレクトリの直下に置く() {
    let mut 失敗 = Vec::new();
    const 生成物: ファイル名の雛形 = ファイル名の雛形::new("{}.blitzasset");
    期待どおりか確認する(&mut 失敗, "名前の鍵 terrain", 生成物.try_鍵を入れる(&"terrain").map(|名前| 名前.to_string()), Ok("terrain.blitzasset".to_string()));
    期待どおりか確認する(&mut 失敗, "名前の鍵 a/b", 生成物.try_鍵を入れる(&"a/b").err(), Some(名前の生成Error::区切り文字を含む));

    let ルート = テストディレクトリを作り直す("仕様の雛形");
    let 木 = テストの木::ルートから組み立てる(ルート.clone());
    let 根 = ルート.外部の道具へ渡すパス().to_path_buf();
    期待どおりか確認する(&mut 失敗, "パスの鍵 terrain", 木.生成物(&"terrain").map(|ファイル| ファイル.外部の道具へ渡すパス().to_path_buf()), Ok(根.join("terrain.blitzasset")));
    期待どおりか確認する(&mut 失敗, "パスの鍵 ../外", 木.生成物(&"../外").err(), Some(名前の生成Error::区切り文字を含む));
    assert!(失敗.is_empty(), "{}", 失敗.join("\n"));
}
