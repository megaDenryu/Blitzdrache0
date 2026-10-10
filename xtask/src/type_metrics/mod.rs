//! 型単位の負債計測。conformのファイル単位検査(100行)では見えない、1つの型への責務集中を
//! 可視化する。implを複数ファイルへ散らせば行数検査は通過するが、Rustの可視性はモジュール
//! 単位で決まるため、同一モジュール木のすべてのファイルがその型の全privateフィールドへ触れる。
//! 参照: CLAUDE.md「切り出しの根拠義務（パーシャル規約、2026-07-25制定）」
//!
//! ここは計測と可視化だけを行い、閾値の判定は持たない。現状の値を上限として台帳へ登録し増えたら落とす
//! 検査は`conform/type_metrics_ledger`が持つ。計測の道具と、その値を規約として縛る台帳は別々に育つためである。
//!
//! 走査は構文解析器を持たない行単位の照合であり、次の精度限界がある。文字列リテラルとコメントの
//! 中にある struct・impl・fn・波括弧を実コードと区別できないため、誤検出と深さのずれが起こりうる。
//! マクロが生成する型とメソッドは行に現れないため数えられない。関数やimplの内側で入れ子に定義した
//! 型は数えない。列挙の選択肢は本体の直下で識別子から始まる行として数えるため、選択肢のタプルを複数行へ折り返した中身の行も
//! 1つの選択肢として数えてしまう。
//!
//! 型は定義ファイルと型名の組で識別する。同じ名前の定義が複数あるときのimplブロックの引き当ては、
//! 綴られた経路と`use`宣言から定義を確定できたときだけ行い、確定できなければ違反として報告する(`definition_index`)。
//! 定義が走査に現れない型(型別名・外部の型・マクロが作る型)のimplは、そのimplのファイルごとに分かれて数えられる。
//! 同じファイルの中で`#[cfg]`により切り替わる同名の定義は、どちらの構成で数えるかを走査が決められないため、
//! どちらかへ寄せずに両方を保持する。隠れると困る場面での違反の報告は`conform/type_metrics_ledger`が行う。

mod attribution_input;
mod body_kind;
mod declaration_amount;
mod definition_index;
#[cfg(test)]
mod definition_index_test_material;
#[cfg(test)]
mod definition_index_tests;
mod definition_line;
mod error;
mod file_observation;
mod impl_attribution;
mod impl_line;
mod import_index;
mod import_line;
mod import_tree;
mod keyword;
mod location_declarations;
mod measurement_table;
mod member_line;
mod metrics;
#[cfg(test)]
mod metrics_tests;
mod observation;
mod report;
mod rust_module;
mod scan;
#[cfg(test)]
mod scan_tests;
mod type_location;
mod type_path;
#[path = "生成物の除外.rs"]
mod 生成物の除外;

use std::path::PathBuf;
use std::process::ExitCode;

use crate::file_scan;
use crate::リポジトリのパス::リポジトリの中のパス;

pub use declaration_amount::宣言の分量;
pub use error::型計測Error;
pub use file_observation::ファイルの観測;
pub use impl_attribution::定義の候補が複数ある実装ブロック;
pub use keyword::修飾子を取り除く;
pub use location_declarations::所在に現れた宣言List;
pub use metrics::{型計測, 走査範囲の型計測, 集計する};
pub use observation::観測;
pub use rust_module::モジュールの位置;
pub use type_location::型の所在;
pub use 生成物の除外::生成物を除いた観測;

const 表示件数: usize = 20;

pub fn 型ごとの分量を計測する() -> ExitCode {
    match 生成物を除いた観測::try_走査対象から集める(&crate::リポジトリのパス::リポジトリの中の木を組み立てる()) {
        Ok(観測) => {
            report::上位を表示する(&集計する(&観測.観測一覧), 表示件数);
            report::除いた生成物を表示する(&観測.除いた生成物一覧);
            ExitCode::SUCCESS
        }
        Err(誤り) => {
            eprintln!("[xtask] type-metricsを実行できなかった: {誤り}");
            ExitCode::FAILURE
        }
    }
}

/// 走査対象のRustファイルを1本ずつ読み、パスと原文の対を並べる。Graphiteの生成物を見出しで見分けるために原文を要るため、観測へ写す前の段で返す。
/// 計測とconformの台帳検査と自由関数の検査は、これを `生成物を除いた観測` へ通してから使う。
/// 走査するのはクレートの置き場と開発ツールのソースであり、パスはリポジトリのルートからの相対で返す(台帳と報告の表記)。
pub fn try_走査対象の原文を集める(リポジトリ: &リポジトリの中のパス) -> Result<Vec<(PathBuf, String)>, 型計測Error> {
    let 走査する木 = [リポジトリ.クレートの置き場().このディレクトリ(), リポジトリ.開発ツールのパッケージ().ソース().このディレクトリ()];
    let ファイル一覧 = file_scan::try_リポジトリの中の木の下のファイルを集める(リポジトリ, &走査する木, &["rs"])?;
    let mut 結果 = Vec::with_capacity(ファイル一覧.len());
    for (相対, ファイル) in ファイル一覧 {
        let 内容 = ファイル.try_文字列として読む().map_err(|誤り| 型計測Error::計測対象のファイルを読めなかった { パス: 相対.clone(), 誤り })?;
        結果.push((相対, 内容));
    }
    Ok(結果)
}
