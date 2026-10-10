//! 作ったライセンス表示: cargo-about が書き出し、ライセンスを決められない第三者のクレートが無いことを確かめた第三者のライセンス表示のファイル。
//!
//! cargo-about を起動する側(ライセンス表示の作り手)と、その出力から成否を判断する側(この型を作る関数)を分けてある。
//! 判断の側は起動を含まないため、失敗したときの扱いと、成功した後に警告を確かめることを、cargo-about の無い PC でも試験で固定できる。

use std::process::Output;

use blitz_file::絶対ファイルパス;

use super::インストーラーの組み立てのエラーの定義::インストーラーの組み立てError;
use super::ライセンス表示の生成の警告の定義::ライセンス表示の生成の警告;
use super::ワークスペースのクレート名の一覧の定義::ワークスペースのクレート名Set;

pub(super) struct 作ったライセンス表示(絶対ファイルパス);

impl 作ったライセンス表示 {
    /// cargo about generate の出力から成否を判断する。失敗なら標準エラーの全文を持つエラーを、成功でもライセンスを決められなかった第三者のクレートがあればそのエラーを返す。
    pub(super) fn try_from_cargo_aboutの出力(
        出力: Output, 自身のクレート: &ワークスペースのクレート名Set, 書き出した先: 絶対ファイルパス
    ) -> Result<Self, インストーラーの組み立てError> {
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

    /// ISCC.exe へ渡すファイル。
    pub(super) fn パス(&self) -> &絶対ファイルパス {
        &self.0
    }
}

#[cfg(test)]
mod tests {
    use std::process::{ExitStatus, Output};

    use blitz_file::{ファイル名, 相対ディレクトリパス, 絶対ディレクトリパス, 絶対ファイルパス};

    use super::作ったライセンス表示;
    use crate::インストーラーの組み立て::インストーラーの組み立てError;
    use crate::インストーラーの組み立て::ワークスペースのクレート名の一覧の定義::ワークスペースのクレート名Set;

    const 第三者の警告: &str = "warning: unable to synthesize license expression for 'foo 1.2.3': no license\n";

    /// 終了コード(Windows)か待ちの状態(Unix)の生の値から、cargo-about の出力を真似る。0 が成功である。
    fn 出力(終了の生の値: u8, 標準エラー: &str) -> Output {
        #[cfg(windows)]
        let 終了状態 = <ExitStatus as std::os::windows::process::ExitStatusExt>::from_raw(u32::from(終了の生の値));
        #[cfg(unix)]
        let 終了状態 = <ExitStatus as std::os::unix::process::ExitStatusExt>::from_raw(i32::from(終了の生の値) << 8);
        Output {
            status: 終了状態,
            stdout: Vec::new(),
            stderr: 標準エラー.as_bytes().to_vec(),
        }
    }

    fn 書き出した先() -> 絶対ファイルパス {
        let 置き場 = 絶対ディレクトリパス::try_osの一時ディレクトリ().unwrap_or_else(|理由| panic!("OSの一時ディレクトリを決められない: {理由}"));
        置き場.相対ファイルパスを繋ぐ(&相対ディレクトリパス::根().ファイル(ファイル名::new("notices.html")))
    }

    fn 判断する(出力: Output) -> Result<絶対ファイルパス, インストーラーの組み立てError> {
        let 自身 = ワークスペースのクレート名Set::from名前(&["blitz_math"]);
        作ったライセンス表示::try_from_cargo_aboutの出力(出力, &自身, 書き出した先()).map(|表示| 表示.パス().clone())
    }

    #[test]
    fn 失敗したら標準エラーの全文を持つ失敗にする() {
        match 判断する(出力(1, "error: about.toml を読めない\n")) {
            Err(インストーラーの組み立てError::ライセンス表示の生成が失敗した { 終了状態, 標準エラー }) => {
                assert!(!終了状態.success());
                assert_eq!(標準エラー, "error: about.toml を読めない\n");
            }
            その他 => panic!("生成の失敗になるはずが {その他:?} になった"),
        }
    }

    #[test]
    fn 成功しても決められなかった第三者のクレートがあれば失敗にする() {
        let 結果 = 判断する(出力(0, 第三者の警告));
        assert!(matches!(結果, Err(インストーラーの組み立てError::ライセンスを決められなかったクレートがある { .. })), "{結果:?}");
    }

    #[test]
    fn 成功して第三者の警告が無ければ書き出した先を持つ() {
        let 結果 = 判断する(出力(0, "warning: unable to synthesize license expression for 'blitz_math 0.1.0': x\n"));
        assert_eq!(結果.ok(), Some(書き出した先()));
    }
}
