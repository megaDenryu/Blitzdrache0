//! @explain 外部Vulkanエラーと数学境界のエラーを公開エラー型へ閉じ込める変換。

use super::レンダラーError;
use crate::vulkan失敗コード::Vulkan失敗コード;

impl From<ash::LoadingError> for レンダラーError {
    fn from(エラー: ash::LoadingError) -> Self {
        Self::ローダー読み込み失敗(エラー.to_string())
    }
}

impl From<ash::vk::Result> for レンダラーError {
    fn from(結果: ash::vk::Result) -> Self {
        Self::Vulkan呼び出し失敗(Vulkan失敗コード::new(結果))
    }
}

/// @explain @purpose 多段を計算する関数が返す失敗を、層の`多段Error`を経て`レンダラーError`へ変換する。
/// 2段の`#[from]`は連鎖しないため、`?`で直接伝播できるようここで明示する。
impl From<super::多段の計算Error> for レンダラーError {
    fn from(エラー: super::多段の計算Error) -> Self {
        Self::多段不正(crate::error::多段Error::構築失敗(エラー))
    }
}

impl From<blitz_math::大域ワールド位置の変換Error> for レンダラーError {
    fn from(エラー: blitz_math::大域ワールド位置の変換Error) -> Self {
        Self::カメラ相対変換失敗(エラー)
    }
}

/// @explain @purpose 間接照明の層の内側の2つの失敗を、層の型を経て`レンダラーError`へ変換する。
/// 2段の`#[from]`は連鎖しないため、`?`で直接伝播できるようここで明示する。
impl From<crate::間接照明::間接照明契約Error> for レンダラーError {
    fn from(エラー: crate::間接照明::間接照明契約Error) -> Self {
        Self::間接照明不正(エラー.into())
    }
}

impl From<crate::間接照明::間接照明入力不一致Error> for レンダラーError {
    fn from(エラー: crate::間接照明::間接照明入力不一致Error) -> Self {
        Self::間接照明不正(エラー.into())
    }
}
