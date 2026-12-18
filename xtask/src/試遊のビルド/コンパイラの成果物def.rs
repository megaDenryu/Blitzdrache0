//! @external @explain @purpose @rejected コンパイラの成果物: cargo の `--message-format json-render-diagnostics` が出す `compiler-artifact` の1件。組んだクレートの名前と、そのクレートが作ったファイルのパスを持つ。
//!
//! パスは cargo が実際に作ったファイルを名指す。古いファイルを名前で探さず、この知らせから選ぶのは、前の回の成果物を取り違えないためである。

use blitz_file::{ファイル名, 拡張子, 絶対ファイルパス};
use serde_json::Value;

use super::cargoの出力def::Cargoの出力;
use super::外部の道具の呼び出しerror::外部の道具の呼び出しError;

const 成果物の知らせの種類: &str = "compiler-artifact";

pub(crate) struct コンパイラの成果物 {
    クレート名: String,
    実行ファイル: Option<絶対ファイルパス>, // 実行ファイルを作らないクレートでは None
    ファイルlist: Vec<絶対ファイルパス>,    // クレートが作った全部のファイル(DLL・インポートライブラリ・PDB など)
}

impl コンパイラの成果物 {
    /// @explain @contract cargo の出力の1行を読んだ値から作る。成果物の知らせでなければ None である。成果物の知らせなのに形が違えば断る。
    pub(super) fn try_from知らせ(知らせ: &Value) -> Result<Option<Self>, 外部の道具の呼び出しError> {
        if 知らせ.get("reason").and_then(Value::as_str) != Some(成果物の知らせの種類) {
            return Ok(None);
        }
        let 読めない = |事由: &str| 外部の道具の呼び出しError::出力を読めない {
            道具: Cargoの出力::道具の名前,
            事由: format!("{成果物の知らせの種類}の{事由}"),
        };
        // @external @contract 注意: "target" は cargo の JSON の項目名であり、コード健康診断の出力の木ではない。
        let クレート名 = 知らせ.pointer("/target/name").and_then(Value::as_str).ok_or_else(|| 読めない("組んだクレートの名前が無い"))?;
        let ファイル名list = 知らせ.get("filenames").and_then(Value::as_array).ok_or_else(|| 読めない("filenames が無い"))?;
        let ファイルlist = ファイル名list
            .iter()
            .map(|名前| 名前.as_str().ok_or_else(|| 読めない("filenames に文字列でない項目がある")).and_then(Self::try_from出力のパス))
            .collect::<Result<Vec<_>, _>>()?;
        let 実行ファイル = 知らせ.get("executable").and_then(Value::as_str).map(Self::try_from出力のパス).transpose()?;
        Ok(Some(Self {
            クレート名: クレート名.to_string(),
            実行ファイル,
            ファイルlist,
        }))
    }

    fn try_from出力のパス(パス: &str) -> Result<絶対ファイルパス, 外部の道具の呼び出しError> {
        絶対ファイルパス::try_from起動引数(パス).map_err(|理由| 外部の道具の呼び出しError::出力のパスを決められなかった {
            道具: Cargoの出力::道具の名前, 理由
        })
    }

    pub(crate) fn クレート名(&self) -> &str {
        &self.クレート名
    }

    pub(crate) fn 実行ファイル(&self) -> Option<&絶対ファイルパス> {
        self.実行ファイル.as_ref()
    }

    pub(super) fn find名前のdll(&self, 名前: &ファイル名) -> Option<&絶対ファイルパス> {
        // @external Windows のファイル名は大文字と小文字を区別しないため、区別せずに比べる。
        let 探す名前 = 名前.to_string();
        self.ファイルlist.iter().find(|パス| パス.この拡張子を持つか(拡張子::new("dll")) && パス.名前の表記().eq_ignore_ascii_case(&探す名前))
    }

    /// @explain 作ったファイルのうち、デバッグ情報(PDB)。
    pub(super) fn iterデバッグ情報(&self) -> impl Iterator<Item = &絶対ファイルパス> {
        self.ファイルlist.iter().filter(|パス| パス.この拡張子を持つか(拡張子::new("pdb")))
    }
}
