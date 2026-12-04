//! 欄が集めるコンポーネント: 部分木から集めた物へのハンドルの欄(欄の種類2)が、部分木のパーツから集めるコンポーネントの種類。エンジンのコンポーネントか、ゲームのコンポーネントである。
//! 注意: この型の形を変えたら、目録の開発バージョンを上げる。

use blitz_design::{MValueObject, M不変Data};
use serde::{Deserialize, Serialize};

use crate::{エンジンのコンポーネントKind, ゲームのコンポーネントの不変の識別子};

/// 欄が集めるコンポーネントとは、部分木から集めた物へのハンドルの欄が、部分木のパーツから集めるコンポーネントの種類のことである。
#[derive(Debug, Clone, PartialEq, Eq, Hash, Serialize, Deserialize)]
pub enum 欄が集めるコンポーネント {
    /// エンジンのコンポーネント。
    エンジン(エンジンのコンポーネントKind),
    /// ゲームのコンポーネント。
    ゲーム(ゲームのコンポーネントの不変の識別子),
}

impl M不変Data for 欄が集めるコンポーネント {}
impl MValueObject for 欄が集めるコンポーネント {}
