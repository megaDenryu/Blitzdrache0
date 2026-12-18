//! @purpose 作ったライセンス表示: cargo-about が書き出し、ライセンスを決められない第三者のクレートが無いことを確かめた第三者のライセンス表示のファイル。
//!
//! cargo-about を起動する側(ライセンス表示の作り手)と、その出力から成否を判断する側(この型を作る関数)を分けてある。
//! 判断の側は起動を含まないため、失敗したときの扱いと、成功した後に警告を確かめることを、cargo-about の無い PC でもテストで固定できる。

use std::process::Output;

use blitz_file::絶対ファイルパス;

use super::インストーラーの組み立てerror::インストーラーの組み立てError;
use super::ライセンス表示の生成の警告def::ライセンス表示の生成の警告;
use super::ワークスペースのクレート名の一覧def::ワークスペースのクレート名Set;

pub(super) struct 作ったライセンス表示(絶対ファイルパス);

impl 作ったライセンス表示 {
    /// @explain cargo about generate の出力から成否を判断する。失敗なら標準エラーの全文を持つエラーを、成功でもライセンスを決められなかった第三者のクレートがあればそのエラーを返す。
    pub(super) fn try_from_cargo_aboutの出力(出力: Output, 自身のクレート: &ワークスペースのクレート名Set, 書き出した先: 絶対ファイルパス) -> Result<Self, インストーラーの組み立てError> {
        let 警告 = ライセンス表示の生成の警告::from標準エラー(&出力.stderr);
        if !出力.status.success() {
            return Err(インストーラーの組み立てError::ライセンス表示の生成が失敗した {
                終了状態: 出力.status,
                標準エラー: 警告.標準エラーの全文を取り出す(),
            });
        }
        警告.checkライセンスを決められなかった第三者のクレートが無いこと(自身のクレート)?;
        Ok(Self(書き出した先))
    }

    /// @explain ISCC.exe へ渡すファイル。
    pub(super) fn パス(&self) -> &絶対ファイルパス {
        &self.0
    }
}
