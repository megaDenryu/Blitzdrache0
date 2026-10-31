//! 解決したクレートSet: 本番のビルド1つの依存の解決(`cargo tree` の通常の依存)に出るクレートの名前の集まり。
//!
//! 本番のビルドを組むコマンドと同じパッケージの選択と機能の指定を `cargo tree` に渡し、通常の依存だけを読む。
//! `cargo metadata` の解決はワークスペース全体で機能を足し合わせるため、本番のビルドの解決とは違う答えになり、使わない。
//! 出力の行を読めないときと、起点のクレートが出力に無いときは、空の集まりを合格にせず誤りで返す。

use std::collections::BTreeSet;
use std::process::Command;

use super::rustcの指定の環境変数を外す;
use super::本番のビルドdef::本番のビルド;
use super::本番の漏れerrordef::本番の漏れError;
use super::禁じるクレートdef::禁じるクレート;
use crate::リポジトリのパス::リポジトリのルート;

pub(super) struct 解決したクレートSet(BTreeSet<String>);

impl 解決したクレートSet {
    /// 本番のビルドの依存の解決を cargo tree に求めて読む。cargo は、リポジトリのルートで起動する。
    pub(super) fn try_readビルド(ビルド: 本番のビルド) -> Result<Self, 本番の漏れError> {
        let ルート = リポジトリのルート();
        let mut 命令 = Command::new("cargo");
        命令.args(ビルド.依存の解決の引数()).current_dir(ルート.外部の道具へ渡すパス());
        rustcの指定の環境変数を外す(&mut 命令);
        let 出力 = 命令.output().map_err(|誤り| 本番の漏れError::依存の解決の道具cargoを起こせなかった { ビルド名: ビルド.名前(), 誤り })?;
        if !出力.status.success() {
            return Err(本番の漏れError::依存の解決の道具cargoが失敗した {
                ビルド名: ビルド.名前(),
                終了状態: 出力.status.to_string(),
                標準エラー: String::from_utf8_lossy(&出力.stderr).into_owned(),
            });
        }
        let 標準出力 = String::from_utf8(出力.stdout).map_err(|_| 本番の漏れError::依存の解決の出力がUTF8でない { ビルド名: ビルド.名前() })?;
        Self::try_parse出力(ビルド, &標準出力)
    }

    /// cargo tree の出力(`--prefix none --format "{p}"`)を解析する。各行の先頭は「クレート名 v版」である。名前のハイフンは下線に直して持つ。
    fn try_parse出力(ビルド: 本番のビルド, 出力: &str) -> Result<Self, 本番の漏れError> {
        let mut 名前set = BTreeSet::new();
        for 行 in 出力.lines().filter(|行| !行.trim().is_empty()) {
            let mut 語 = 行.split_whitespace();
            let (Some(名前), Some(版)) = (語.next(), 語.next()) else {
                return Err(本番の漏れError::依存の解決の出力を解析できない {
                    ビルド名: ビルド.名前(), 行: 行.to_string()
                });
            };
            if !版.starts_with('v') {
                return Err(本番の漏れError::依存の解決の出力を解析できない {
                    ビルド名: ビルド.名前(), 行: 行.to_string()
                });
            }
            名前set.insert(名前.replace('-', "_"));
        }
        let 起点のクレート名 = ビルド.パッケージ名().to_string().replace('-', "_");
        if !名前set.contains(&起点のクレート名) {
            return Err(本番の漏れError::依存の解決の出力に起点のクレートが無い {
                ビルド名: ビルド.名前(), 起点のクレート名
            });
        }
        Ok(Self(名前set))
    }

    /// 解決に出たクレートの数。
    pub(super) fn 件数(&self) -> usize {
        self.0.len()
    }

    /// 解決に出たクレートのうち、禁じる規則のどれかに当たるもの。
    pub(super) fn 禁じるものを探す(&self, 禁じる規則list: &[禁じるクレート]) -> Vec<String> {
        self.0.iter().filter(|名前| 禁じる規則list.iter().any(|規則| 規則.当たるか(名前))).cloned().collect()
    }
}
