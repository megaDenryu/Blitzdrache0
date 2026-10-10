//! ファイル1つを見るだけでは判定できない検査をまとめて走らせる工程。受け取るのはリポジトリの中の木、
//! 返すのは違反と警告の報告か、検査自体を実行できなかった理由である。
//!
//! ここに集めるのは、依存の白リスト・共有の層のクレートの白リストがゲームの実行ファイルの白リストに含まれること・依存の機能一覧の台帳・文書の節参照・正本と写しが同じ値を持つべき定数の一致・束縛番号の正本と写しの一致・シェーダーの原文に在るべき文字列と在ってはならない文字列・報告の行の文言の契約・ファイル名らしい文字列の重複・材質見本の宣言の写しの一致・シェーダー定数の宣言箇所・照明問い合わせのセットの宣言箇所・廃止した語・型ごとの分量の台帳・パスの組み立ての台帳が名指すファイルの実在・検証の出力が載る木を指す文字列の置き場・設計オントロジーの法則(警告を1つ含む)・設計関係の抽出器が受理する正規形のRustの構文・射影関数の宣言の形・裁定待ちの語の短い版が元の一覧から生成し直した結果と一致すること・エディターだけが使うクレート(エディターの実行ファイルのクレートと、そこから辿れてゲームの実行ファイルからは辿れないクレート)のソースが実行時にリポジトリを読まないことである。
//! どれも複数のファイルを突き合わせて初めて判定でき、走査中の1ファイルからは答えが出ない。

use super::error::規約検査Error;
use super::report::検査の報告;
use super::リポジトリの中のソースの読み手の定義::リポジトリの中のソースの読み手;
use super::{
    dependency_whitelist, depth_contract, doc_section, duplicate_file_literal, free_function_whole_type, lighting_query_declaration, reload_without_device_wait, removed_object_uniform, removed_slot_material_set, removed_view_pass_lighting,
    sample_bodies_consistency, shader_binding, shader_constant, shader_form, shader_uniform_alias, single_lighting_slot_write, type_metrics_ledger, verify_output_place, wording_contract, workspace_dependency_features,
    エディターがリポジトリを読まないことの検査, パスの組み立ての検査, 射影関数の宣言の検査, 抽出器が受理する正規形の検査, 裁定待ちの語の短い版の古さの検査, 設計オントロジーの規約検査,
};
use crate::設計関係のモデル::try_設計関係グラフを抽出する;

pub fn try_複数ファイルを横断する検査の違反一覧を集める(読み手: &リポジトリの中のソースの読み手) -> Result<検査の報告, 規約検査Error> {
    let mut 違反一覧 = Vec::new();
    違反一覧.extend(dependency_whitelist::try_全クレートを検査する(読み手)?);
    違反一覧.extend(workspace_dependency_features::try_全依存を検査する(読み手)?);
    違反一覧.extend(depth_contract::try_全接点を検査する(読み手)?);
    違反一覧.extend(doc_section::try_全文書を検査する(読み手)?);
    違反一覧.extend(shader_constant::try_全定数を検査する(読み手)?);
    違反一覧.extend(shader_binding::try_全束縛番号を検査する(読み手)?);
    違反一覧.extend(shader_form::try_全シェーダーの原文の形を検査する(読み手)?);
    違反一覧.extend(duplicate_file_literal::try_全ファイルを検査する(読み手)?);
    違反一覧.extend(wording_contract::try_全文言を検査する(読み手)?);
    違反一覧.extend(sample_bodies_consistency::try_全宣言を検査する(読み手)?);
    違反一覧.extend(shader_uniform_alias::try_全シェーダーを検査する(読み手)?);
    違反一覧.extend(lighting_query_declaration::try_全シェーダーを検査する(読み手)?);
    違反一覧.extend(removed_object_uniform::try_全ファイルを検査する(読み手)?);
    違反一覧.extend(removed_view_pass_lighting::try_全ファイルを検査する(読み手)?);
    違反一覧.extend(removed_slot_material_set::try_全ファイルを検査する(読み手)?);
    違反一覧.extend(reload_without_device_wait::try_シーン差し替えのgpu全作業完了待ちを検査する(読み手)?);
    違反一覧.extend(single_lighting_slot_write::try_照明問い合わせスロットへの書き込み元を検査する(読み手)?);
    違反一覧.extend(verify_output_place::try_全ファイルを検査する(読み手)?);
    違反一覧.extend(パスの組み立ての検査::台帳の消えたファイルを検査する(読み手));
    違反一覧.extend(裁定待ちの語の短い版の古さの検査::try_短い版が元の一覧と一致するかを検査する(読み手)?);
    let 抽出したもの = try_設計関係グラフを抽出する(読み手.リポジトリ())?;
    違反一覧.extend(抽出器が受理する正規形の検査::抽出したものを検査する(&抽出したもの));
    違反一覧.extend(射影関数の宣言の検査::抽出したものを検査する(&抽出したもの));
    Ok(検査の報告::new(違反一覧, Vec::new())
        .合わせる(dependency_whitelist::共有の層の包含を検査する())
        .合わせる(super::エディターのコアの描画依存の検査::try_コアの依存を検査する(読み手)?)
        .合わせる(エディターがリポジトリを読まないことの検査::try_エディターのソースを検査する(読み手)?)
        .合わせる(type_metrics_ledger::try_全型の分量を台帳と照合する(読み手)?)
        .合わせる(free_function_whole_type::try_全ファイルの自由関数を検査する(読み手)?)
        .合わせる(設計オントロジーの規約検査::try_全ファイルを検査する(読み手)?))
}
