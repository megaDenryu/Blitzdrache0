//! 外部Vulkanエラーと数学境界のエラーを公開エラー型へ閉じ込める変換。

use super::レンダラーError;
use crate::vulkan_failure::Vulkan失敗コード;

impl From<ash::LoadingError> for レンダラーError {
    fn from(誤り: ash::LoadingError) -> Self {
        Self::ローダー読み込み失敗(誤り.to_string())
    }
}

impl From<ash::vk::Result> for レンダラーError {
    fn from(結果: ash::vk::Result) -> Self {
        Self::Vulkan呼び出し失敗(Vulkan失敗コード::new(結果))
    }
}

/// 多段の組み立てが返すライティング入力の失敗を、層の`多段エラー`を経てレンダラーの失敗へ写す。
/// 2段の`#[from]`は連鎖しないため、`?`で直接伝播できるようここで明示する。
impl From<crate::lighting_input::ライティング入力Error> for レンダラーError {
    fn from(誤り: crate::lighting_input::ライティング入力Error) -> Self {
        Self::多段不正(crate::error::多段Error::構築失敗(誤り))
    }
}

impl From<blitz_math::座標変換Error> for レンダラーError {
    fn from(誤り: blitz_math::座標変換Error) -> Self {
        Self::カメラ相対変換失敗(誤り)
    }
}

/// 間接照明の層の内側の2つの失敗を、層の型を経てレンダラーの失敗へ写す。
/// 2段の`#[from]`は連鎖しないため、`?`で直接伝播できるようここで明示する。
impl From<crate::indirect_lighting::間接照明契約Error> for レンダラーError {
    fn from(誤り: crate::indirect_lighting::間接照明契約Error) -> Self {
        Self::間接照明不正(誤り.into())
    }
}

impl From<crate::indirect_lighting::間接照明入力不一致Error> for レンダラーError {
    fn from(誤り: crate::indirect_lighting::間接照明入力不一致Error) -> Self {
        Self::間接照明不正(誤り.into())
    }
}
