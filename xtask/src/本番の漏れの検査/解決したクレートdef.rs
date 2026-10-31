//! 解決したクレートSet: 本番のビルド1つの依存の解決(`cargo tree` の通常の依存)に出るクレートの名前の集まり。
//!
//! 本番のビルドを組むコマンドと同じパッケージの選択と機能の指定を `cargo tree` に渡し、通常の依存だけを読む。
//! `cargo metadata` の解決はワークスペース全体で機能を足し合わせるため、本番のビルドの解決とは違う答えになり、使わない。
//! 出力の行を読めないときと、起点のクレートが出力に無いときは、空の集まりを合格にせずエラーで返す。

use std::collections::BTreeSet;
use std::process::Command;

use super::本番のビルドdef::本番のビルド;
use super::本番のビルドの構築::rustcの指定の環境変数を外す;
use super::本番の漏れの検査errordef::本番の漏れの検査Error;
use super::正規化したクレート名def::正規化したクレート名;
use super::禁じるクレートdef::禁じるクレート;
use crate::リポジトリのパス::リポジトリのルート;

pub(super) struct 解決したクレートSet(BTreeSet<正規化したクレート名>);

impl 解決したクレートSet {
    /// 本番のビルドの依存の解決を cargo tree に求めて読む。cargo は、リポジトリのルートで起動する。
    pub(super) fn try_readビルド(ビルド: 本番のビルド) -> Result<Self, 本番の漏れの検査Error> {
        let ルート = リポジトリのルート();
        let mut 命令 = Command::new("cargo");
        命令.args(ビルド.依存の解決の引数()).current_dir(ルート.外部の道具へ渡すパス());
        rustcの指定の環境変数を外す(&mut 命令);
        let 出力 = 命令.output().map_err(|エラー| 本番の漏れの検査Error::依存の解決の道具cargoを起動できなかった { ビルド, エラー })?;
        if !出力.status.success() {
            return Err(本番の漏れの検査Error::依存の解決の道具cargoが失敗した {
                ビルド,
                終了状態: 出力.status.to_string(),
                標準エラー: String::from_utf8_lossy(&出力.stderr).into_owned(),
            });
        }
        let 標準出力 = String::from_utf8(出力.stdout).map_err(|_| 本番の漏れの検査Error::依存の解決の出力がUTF8でない { ビルド })?;
        Self::try_parse出力(ビルド, &標準出力)
    }

    /// cargo tree の出力(`--prefix none --format "{p}"`)を解析する。各行の先頭は「クレート名 v版」である。名前は正規化したクレート名で持つ。
    fn try_parse出力(ビルド: 本番のビルド, 出力: &str) -> Result<Self, 本番の漏れの検査Error> {
        let mut 名前set = BTreeSet::new();
        for 行 in 出力.lines().filter(|行| !行.trim().is_empty()) {
            let mut 語 = 行.split_whitespace();
            let (Some(名前), Some(版)) = (語.next(), 語.next()) else {
                return Err(本番の漏れの検査Error::依存の解決の出力を解析できない { ビルド, 行: 行.to_string() });
            };
            if !版.starts_with('v') {
                return Err(本番の漏れの検査Error::依存の解決の出力を解析できない { ビルド, 行: 行.to_string() });
            }
            名前set.insert(正規化したクレート名::from宣言の名前(名前));
        }
        let 起点のクレート名 = 正規化したクレート名::fromパッケージ名(&ビルド.パッケージ名());
        if !名前set.contains(&起点のクレート名) {
            return Err(本番の漏れの検査Error::依存の解決の出力に起点のクレートが無い { ビルド, 起点のクレート名 });
        }
        Ok(Self(名前set))
    }

    /// 解決に出たクレートの数。
    pub(super) fn 件数(&self) -> usize {
        self.0.len()
    }

    /// 解決に出たクレートのうち、禁じる規則のどれかに当たるもの。
    pub(super) fn find禁じるクレート(&self, 禁じる規則list: &[禁じるクレート]) -> Vec<正規化したクレート名> {
        self.0.iter().filter(|名前| 禁じる規則list.iter().any(|規則| 規則.当たるか(名前))).cloned().collect()
    }
}
