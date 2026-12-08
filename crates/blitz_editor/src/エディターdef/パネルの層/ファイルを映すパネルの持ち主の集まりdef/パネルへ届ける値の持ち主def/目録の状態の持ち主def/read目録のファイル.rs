//! read目録のファイル: プロジェクトフォルダーの目録のファイルを読んで、目録の状態にする。
//! ファイルが無いことは、ゲームの物の型を使わないプロジェクトでは普通に起きるので、ほかの読めなかった理由と分ける。文字(UTF-8)として読めない中身は、ファイルを読めなかったのでなく、中身が壊れているものとして扱う(契約B5の「壊れている」)。
//! 参照: `_doc/設計/パーツとゲームの物の木の実装/任務Bの作戦と境目の契約.md` の契約B5。

use std::io;

use blitz_game_catalog::{目録, 目録のファイルのJSONのparseError, 目録のファイルのparseError, 目録のファイルのパス, 目録のファイルの内容破損Error};
use blitz_model_editing_view::{目録のファイルのreadError, 目録の状態};
use serde::de::Error as _;

/// 目録のファイルを読んで目録の状態にする。
pub(super) fn read目録のファイル(パス: &目録のファイルのパス) -> 目録の状態 {
    match パス.目録のファイル().try_read文字列() {
        Ok(中身) => match 目録::try_parse目録のファイルの中身(&中身) {
            Ok(目録) => 目録の状態::読めた(目録),
            Err(理由) => 目録の状態::読めなかった(目録のファイルのreadError::中身を読めない(理由)),
        },
        Err(理由) if 理由.kind() == io::ErrorKind::NotFound => 目録の状態::読めなかった(目録のファイルのreadError::ファイルが無い),
        Err(理由) if 理由.kind() == io::ErrorKind::InvalidData => 目録の状態::読めなかった(目録のファイルのreadError::中身を読めない(文字として読めない内容をparseエラーにする(&理由))),
        Err(理由) => 目録の状態::読めなかった(目録のファイルのreadError::ファイルを読めない(理由.to_string())),
    }
}

// 文字として読めない中身を、目録のファイルが壊れている理由にする。JSON の位置は分からないので、行と列は0になる。
fn 文字として読めない内容をparseエラーにする(理由: &io::Error) -> 目録のファイルのparseError {
    let jsonの理由 = 目録のファイルのJSONのparseError::from(serde_json::Error::custom(理由));
    目録のファイルのparseError::壊れている(目録のファイルの内容破損Error::JSONや形が不正(jsonの理由))
}
