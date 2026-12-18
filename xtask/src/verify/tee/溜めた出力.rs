//! @explain 裏で走らせて溜めた子プロセスの出力を、表で走らせた段と同じ流れ(標準出力は標準出力へ、標準エラーは標準エラーへ、ログにも)で流す。

use std::process::Output;

use super::super::コード健康診断の実行error::コード健康診断の実行Error;
use super::{端末とログの両方へ流す出力係, 端末の流れKind};

impl 端末とログの両方へ流す出力係 {
    /// @explain 溜めた出力を流し、段が成功したかを返す。
    pub fn try_溜めた出力を流す(&self, 出力: &Output) -> Result<bool, コード健康診断の実行Error> {
        if !出力.stdout.is_empty() {
            self.try_両方へ書く(&端末の流れKind::標準出力, &出力.stdout)?;
        }
        if !出力.stderr.is_empty() {
            self.try_両方へ書く(&端末の流れKind::標準エラー, &出力.stderr)?;
        }
        Ok(出力.status.success())
    }
}
