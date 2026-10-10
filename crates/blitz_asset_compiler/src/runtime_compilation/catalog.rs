//! 既知の開発用ソースアセットを安定IDと実行時形式の出力名へ対応付ける工程。
//! 世界ごとに何を焼くかは`world`が決め、ここは宣言をコンパイル時カタログとコンパイル対象一覧へ写す。
//! 対象1件の型は`compile_target`が持つ。
//!
//! 置き場と世界と2つのカタログはコンパイルのサービス型が保持しているため、この工程は何も持参されない。

use blitz_engine::{アセットID, チャンク座標};
use blitz_file::絶対ファイルパス;

use super::chunk_ledger::台帳での扱いKind;
use super::compilation::実行時アセットのコンパイル;
use super::compile_target::コンパイル対象;
use crate::source_asset_paths::宣言したソース;

/// ストリーミング対象でないアセットは世界の原点チャンクへ帰属させる。
/// 参照: `_doc/計画/ユビキタス言語.md`「所有チャンク」
const 原点チャンク: チャンク座標 = チャンク座標::new(0, 0);

/// ソースの形式と、形式ごとに要る付随の宣言は`source_kind`が持つ。宣言の書き手が同じ文字列で参照できるよう、ここから見せ直す。
pub(super) use super::source_kind::{ソースKind, 同居植生宣言};

/// 世界へ焼くアセット1件の宣言。`必須`はソースが無いときに失敗させるかどうかである。
/// `実行時へ焼く`が偽の定義は、他のアセットが素材として読むだけのソースであり、コンパイル時カタログへは載るが実行時形式は作らない。
/// `ソース`はソースルートの下の宣言したファイルを選ぶ値であり、宣言側は起点の実パスを持たない。
pub(super) struct アセット定義 {
    pub(super) 名前: &'static str,
    pub(super) ソース: 宣言したソース,
    pub(super) 必須: bool,
    pub(super) 実行時へ焼く: bool,
    pub(super) 種別: ソースKind,
}

impl 実行時アセットのコンパイル {
    /// チャンク以外に焼く宣言をコンパイル時カタログへ写し、実行時形式を作る対象を並べる。
    pub(super) fn try_アセット宣言をカタログへ写す(&mut self) -> Result<Vec<コンパイル対象>, String> {
        let mut 対象一覧 = Vec::new();
        for 定義 in self.世界.アセット定義一覧() {
            let Some(ソースのファイル) = self.try_宣言のソースを開ける形で参照する(&定義)? else {
                continue;
            };
            let id = アセットID::try_new(定義.名前).map_err(|誤り| 誤り.to_string())?;
            self.コンパイル時カタログ.登録する(id.clone(), ソースのファイル);
            if 定義.実行時へ焼く {
                対象一覧.push(コンパイル対象::try_new(id, 原点チャンク, 定義.種別, &self.出力ルート, 台帳での扱いKind::毎回焼く).map_err(|誤り| 誤り.to_string())?);
            }
        }
        Ok(対象一覧)
    }

    /// 未取得の任意の宣言は値なしを返して飛ばす。必須の宣言のソースが無ければ失敗にする。
    fn try_宣言のソースを開ける形で参照する(&self, 定義: &アセット定義) -> Result<Option<絶対ファイルパス>, String> {
        let ソースのファイル = self.ソースルート.try_宣言したソースのファイル(定義.ソース).map_err(|誤り| 誤り.to_string())?;
        if ソースのファイル.在るか() {
            return Ok(Some(ソースのファイル));
        }
        if 定義.必須 {
            return Err(format!("必須ソースアセットが存在しない: {ソースのファイル}"));
        }
        println!("[compile_assets] 未取得のためスキップ: {ソースのファイル}");
        Ok(None)
    }
}
