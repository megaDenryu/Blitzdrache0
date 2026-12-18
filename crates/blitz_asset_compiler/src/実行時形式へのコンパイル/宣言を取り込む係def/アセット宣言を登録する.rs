//! @explain 既知の開発用ソースアセットを安定IDと実行時形式の出力名へ対応付ける工程。
//! 世界ごとに何を焼くかは`world`が決め、ここは宣言をコンパイル時カタログとコンパイル対象listへ写す。
//! 対象1件の型は`コンパイル対象`が持つ。
//!
//! 世界とソースルートと出力ルートと2つの作業領域(カタログと対象list)は宣言を取り込む係が持っているため、この工程は何も持参されない。

use blitz_engine::{アセットID, チャンク座標};
use blitz_file::絶対ファイルパス;

use super::super::world::アセット定義;
use super::super::コンパイル対象::コンパイル対象;
use super::super::生成台帳を見て焼く::台帳での扱いKind;
use super::宣言を取り込む係;

/// @explain @see ストリーミング対象でないアセットは世界の原点チャンクへ帰属させる。
/// 参照: `_doc/計画/ユビキタス言語/資産ストリーミング/データ/確定した語.md`「所有チャンク」
const 原点チャンク: チャンク座標 = チャンク座標::new(0, 0);

impl 宣言を取り込む係<'_> {
    /// @explain チャンク以外に焼く宣言をコンパイル時カタログへ写し、実行時形式を作る対象を対象listへ並べる。
    pub(super) fn try_アセット宣言をカタログへ登録する(&mut self) -> Result<(), String> {
        for 定義 in self.世界.アセット定義一覧() {
            let Some(ソースのファイル) = self.try_宣言のソースを開ける形で参照する(&定義)? else {
                continue;
            };
            let id = アセットID::try_new(定義.名前).map_err(|エラー| エラー.to_string())?;
            self.コンパイル時カタログ.登録する(id.clone(), ソースのファイル);
            if 定義.実行時へ焼くか {
                self.対象list
                    .push(コンパイル対象::try_new(id, 原点チャンク, 定義.種別, self.出力ルート, 台帳での扱いKind::毎回焼く).map_err(|エラー| エラー.to_string())?);
            }
        }
        Ok(())
    }

    /// @contract 未取得の任意の宣言は値なしを返して飛ばす。必須の宣言のソースが無ければ失敗にする。
    fn try_宣言のソースを開ける形で参照する(&self, 定義: &アセット定義) -> Result<Option<絶対ファイルパス>, String> {
        let ソースのファイル = self.ソースルート.try_宣言したソースのファイル(定義.ソース).map_err(|エラー| エラー.to_string())?;
        if ソースのファイル.在るか() {
            return Ok(Some(ソースのファイル));
        }
        if 定義.必須か {
            return Err(format!("必須ソースアセットが存在しない: {ソースのファイル}"));
        }
        println!("[compile_assets] 未取得のためスキップ: {ソースのファイル}");
        Ok(None)
    }
}
