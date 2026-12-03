//! エンジンのコンポーネントKind: ゲームの物の型の欄が、部分木から集める物として名指すエンジンのコンポーネントの種類。エンジンのコンポーネントは閉じた列挙である(契約B3)。
//! 今は形だけを持つ。光源・当たり判定は、作る先の第7段階ができたときに足す(任務Bの作戦の「命令が決めたこと」)。
//! 注意: この型の形を変えたら、目録の開発バージョンを上げる。

use blitz_design::{MValueObject, M不変Data};
use serde::{Deserialize, Serialize};

/// エンジンのコンポーネントKindとは、エンジンが持つコンポーネントの種類を数え上げた列挙のことである。
#[derive(Debug, Clone, Copy, PartialEq, Eq, PartialOrd, Ord, Hash, Serialize, Deserialize)]
pub enum エンジンのコンポーネントKind {
    /// 形のコンポーネント。
    形,
}

impl M不変Data for エンジンのコンポーネントKind {}
impl MValueObject for エンジンのコンポーネントKind {}
