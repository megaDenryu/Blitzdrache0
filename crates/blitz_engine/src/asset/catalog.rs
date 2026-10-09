//! カタログ: 安定IDと生成物のファイルの対応表。パス直接参照を禁じる要石であり、
//! ロードAPIはカタログとIDのみを受ける。
//!
//! 生成物の指し方を型の引数に持つ。`カタログ`(既定の引数)は生成物を絶対ファイルパスで指す読んだ後の形であり、ゲームの読み口はこれだけを受け取る。
//! `ファイルに書くカタログ` は生成物をカタログの並ぶディレクトリからの相対ファイルパスで指す、ファイルの中身の形である。資産のコンパイラが組み立てて書き、`実行時カタログのファイル` が読むときに絶対ファイルパスへ繋ぐ。
//! 2つを型で分けるのは、相対のまま読み口へ渡すと作業ディレクトリを基準に開いてしまい、置き場を移した実行で生成物が見つからないためである。
//! 参照: `_doc/計画/ユビキタス言語.md`「カタログ」、`_doc/設計/パスの宣言.md`。

use std::collections::HashMap;
use std::path::PathBuf;

use blitz_file::{相対ファイルパス, 絶対ファイルパス};

use super::id::アセットID;
use super::{asset_metadata::アセットメタデータ, catalog_entry::カタログ項目, world_provenance::世界の由来};

/// アセットID → 生成物の対応表。
#[derive(Debug)]
pub struct カタログ<生成物の指し方 = 絶対ファイルパス> {
    登録一覧: HashMap<アセットID, カタログ項目<生成物の指し方>>,
    世界の由来: 世界の由来,
}

/// 生成物をカタログの並ぶディレクトリからの相対ファイルパスで指す、ファイルに書く形のカタログ。
pub type ファイルに書くカタログ = カタログ<相対ファイルパス>;

impl<生成物の指し方> カタログ<生成物の指し方> {
    /// 空のカタログを作る。
    pub fn empty() -> Self {
        Self {
            登録一覧: HashMap::new(),
            世界の由来: 世界の由来::生成による由来を持たない,
        }
    }

    pub fn set世界の由来(&mut self, 世界の由来: 世界の由来) {
        self.世界の由来 = 世界の由来;
    }

    pub fn 世界の由来(&self) -> 世界の由来 {
        self.世界の由来
    }

    /// アセットIDに生成物を対応付ける。
    pub fn 登録する(&mut self, id: アセットID, 生成物: 生成物の指し方) {
        self.詳細を登録する(id, 生成物, Vec::new(), アセットメタデータ::default());
    }

    pub fn 詳細を登録する(&mut self, id: アセットID, 実行時パス: 生成物の指し方, ソース依存一覧: Vec<PathBuf>, メタデータ: アセットメタデータ) {
        self.登録一覧.insert(id, カタログ項目::new(実行時パス, ソース依存一覧, メタデータ));
    }

    /// アセットIDから生成物を参照する。未登録なら`None`。
    pub fn パスを参照する(&self, id: &アセットID) -> Option<&生成物の指し方> {
        self.登録一覧.get(id).map(カタログ項目::実行時パス)
    }

    pub fn 項目を参照する(&self, id: &アセットID) -> Option<&カタログ項目<生成物の指し方>> {
        self.登録一覧.get(id)
    }

    /// ホットリロード監視用にID・生成物の組を列挙する。
    pub fn 全登録を走査する(&self) -> impl Iterator<Item = (&アセットID, &生成物の指し方)> {
        self.登録一覧.iter().map(|(id, 項目)| (id, 項目.実行時パス()))
    }

    pub fn 全項目を走査する(&self) -> impl Iterator<Item = (&アセットID, &カタログ項目<生成物の指し方>)> {
        self.登録一覧.iter()
    }
}

impl<生成物の指し方> Default for カタログ<生成物の指し方> {
    fn default() -> Self {
        Self::empty()
    }
}

#[cfg(test)]
mod tests {
    use blitz_file::相対ファイルパス;

    use super::super::id::アセットID;
    use super::ファイルに書くカタログ;

    fn 試験用id(名前: &str) -> アセットID {
        match アセットID::try_new(名前) {
            Ok(id) => id,
            Err(誤り) => panic!("試験用IDの生成に失敗した: {誤り}"),
        }
    }

    fn 試験用の生成物() -> 相対ファイルパス {
        match 相対ファイルパス::try_from斜線で区切った表記("smoke/quad.blitzasset") {
            Ok(パス) => パス,
            Err(誤り) => panic!("試験用の相対ファイルパスを作れない: {誤り}"),
        }
    }

    #[test]
    fn 登録したパスを参照できる() {
        let id = 試験用id("quad");
        let mut カタログ = ファイルに書くカタログ::empty();
        カタログ.登録する(id.clone(), 試験用の生成物());

        assert_eq!(カタログ.パスを参照する(&id), Some(&試験用の生成物()));
    }

    #[test]
    fn 未登録のidはnoneを返す() {
        let カタログ = ファイルに書くカタログ::empty();

        assert_eq!(カタログ.パスを参照する(&試験用id("未登録")), None);
    }

    #[test]
    fn 全登録を走査できる() {
        let id = 試験用id("quad");
        let mut カタログ = ファイルに書くカタログ::empty();
        カタログ.登録する(id.clone(), 試験用の生成物());

        let 生成物 = 試験用の生成物();
        let 走査結果: Vec<_> = カタログ.全登録を走査する().collect();
        assert_eq!(走査結果, vec![(&id, &生成物)]);
    }
}
