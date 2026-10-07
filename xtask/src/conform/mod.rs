//! 規約適合の機械検査。CLAUDE.mdの規約を文書ではなく検査コードで守らせる。
//! 参照: CLAUDE.md「ファイル・関数の分割」「型安全性」「依存の設計」。

mod allow_lint;
pub(crate) mod cargo_toml_parse;
mod declaration_comment_line;
mod dependency_whitelist;
mod depth_contract;
mod doc_reference;
mod doc_section;
mod drop_impl;
mod duplicate_file_literal;
mod ecs_abstract_name;
pub(crate) mod error;
mod forbidden_strings;
mod free_function_whole_type;
#[path = "graphiteのコード.rs"]
pub(crate) mod graphiteのコード;
mod lighting_query_declaration;
mod line_count;
mod module_import_boundary;
mod particle_reference;
mod reload_without_device_wait;
mod removed_object_uniform;
mod removed_slot_material_set;
mod removed_view_pass_lighting;
mod report;
mod rigid_raw_triplet;
mod sample_bodies_consistency;
mod section_reference;
mod shader_binding;
mod shader_constant;
mod shader_form;
mod shader_uniform_alias;
mod single_file;
mod single_lighting_slot_write;
pub(crate) mod source_lexing;
mod split_debt;
mod test_directory_layout;
mod test_file;
mod two_tier_fold_boundary;
mod type_metrics_ledger;
mod verify_output_place;
mod violation;
mod warning;
mod wording_contract;
mod workspace_dependency_features;
#[path = "エディターがリポジトリを読まないことの検査.rs"]
mod エディターがリポジトリを読まないことの検査;
#[path = "エディターのコアの描画依存の検査.rs"]
mod エディターのコアの描画依存の検査;
#[path = "クレート依存の一覧の定義.rs"]
mod クレート依存の一覧の定義;
#[path = "ソースごとの判定.rs"]
mod ソースごとの判定;
#[path = "射影関数の宣言の検査.rs"]
mod 射影関数の宣言の検査;
#[cfg(test)]
#[path = "射影関数の宣言の検査の試験.rs"]
mod 射影関数の宣言の検査の試験;
#[path = "抽出器が受理する正規形の検査.rs"]
mod 抽出器が受理する正規形の検査;
#[path = "検査した件数の報告.rs"]
mod 検査した件数の報告;
#[path = "行数の超過を許す台帳.rs"]
mod 行数の超過を許す台帳;
#[path = "裁定待ちの語の短い版の古さの検査.rs"]
mod 裁定待ちの語の短い版の古さの検査;
#[path = "複数のファイルを横断する検査.rs"]
mod 複数のファイルを横断する検査;
#[path = "設計オントロジーの規約検査.rs"]
pub(crate) mod 設計オントロジーの規約検査;
#[path = "走査した原文の一覧.rs"]
pub(crate) mod 走査した原文の一覧;

use std::process::ExitCode;

use crate::file_scan;
use crate::リポジトリのパス::{リポジトリの中のパス, リポジトリの中の木を組み立てる};
use error::規約検査の破れ;
use report::検査の報告;

const 検査対象拡張子一覧: [&str; 4] = ["rs", "slang", "md", "ts"];

pub fn 規約を検査する() -> ExitCode {
    match 全違反を集める(&リポジトリの中の木を組み立てる()) {
        Ok(報告) => 報告.表示して終了コードを返す(),
        Err(破れ) => {
            eprintln!("[xtask] conformの検査を実行できなかった: {破れ}");
            ExitCode::FAILURE
        }
    }
}

/// 走査・ファイル単位・全体の3段を順に回して違反と警告を集める。どの段で検査を実行できなくても同じ破れの型で返るため、
/// 段ごとに終了コードへの写し方を書き分けない。
fn 全違反を集める(リポジトリ: &リポジトリの中のパス) -> Result<検査の報告, 規約検査の破れ> {
    let 検査対象の木 = [
        リポジトリ.クレートの置き場().このディレクトリ(),
        リポジトリ.開発ツールのパッケージ().ソース().このディレクトリ(),
        リポジトリ.シェーダーの置き場().このディレクトリ(),
        リポジトリ.エディター画面のパッケージ().ソース().このディレクトリ(),
    ];
    let ファイル一覧 = file_scan::リポジトリの中の木の下を集める(リポジトリ, &検査対象の木, &検査対象拡張子一覧)?;
    Ok(single_file::ファイル単位の検査を行う(&ファイル一覧)?.合わせる(複数のファイルを横断する検査::複数ファイルを横断する検査の違反一覧を集める(リポジトリ)?))
}
