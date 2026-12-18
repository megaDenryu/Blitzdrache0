//! @coupled @explain キーかボタン: 台本の「押す・離す・押して離す」が名指す、キーボードのキー1つかマウスのボタン1つ。名前と、エディターに行わせる人の入力との対応は、このファイルの1か所が持つ。
//! キーの名前は、ゲームの開発用の実行ファイルの入力の台本(`--input-script`)と同じく winit の `KeyCode` の名前にし、同じキーだけを受け付ける。キーを足すときは、`blitz_app_dev` の `入力の台本def/キーの名前.rs` と、親のファイルの `台本の書き方` と合わせて書き換える。
//! キーごとに、ゲームが押している間だけ読むキーか、押し下げたことを覚えるキーかを、名前と並べて表に持つ。押している間だけ読むキーは、同じ描画で押して離すと何も起きないため、台本の「押して離す」に書けない。区別の正本は `blitz_game_host` の `input/ゲーム操作のキー.rs`(矢印と ShiftLeft)と `input.rs`(カメラの操作の WASDQE)であり、そちらの区別を変えたら、この表も直す。

use blitz_design::{MValueObject, M不変Data};
use blitz_editor::起動の入口::{マウスのボタンKind, メインのウインドウへのキーの操作, メインのウインドウへの人の入力, 開発用の起動が行わせる操作};
use winit::keyboard::KeyCode;

/// @explain キーかボタンとは、台本が押すか離す、キーボードのキー1つ(キーボード上の物理位置)かマウスのボタン1つのことである。
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub(super) enum キーかボタン {
    キー(KeyCode),
    ボタン(マウスのボタンKind),
}

impl M不変Data for キーかボタン {}
impl MValueObject for キーかボタン {}

impl キーかボタン {
    /// @explain 台本に書いたキーかボタンの名前を読む。受け付けない名前なら None を返す。
    pub(super) fn parse名前(名前: &str) -> Option<Self> {
        let ボタン = match 名前 {
            "左ボタン" => マウスのボタンKind::左,
            "右ボタン" => マウスのボタンKind::右,
            "真ん中ボタン" => マウスのボタンKind::真ん中,
            キーの名前 => return findキー(キーの名前).map(Self::キー),
        };
        Some(Self::ボタン(ボタン))
    }

    /// @explain @contract キーボードのキーか。キーはゲームが入力を受け取っているあいだだけ、ボタンは再生中だけ行わせる。
    pub(super) fn キーか(self) -> bool {
        matches!(self, Self::キー(_))
    }

    /// @coupled @explain 同じ描画で押して離したときに効くか。ボタンと、ゲームが押し下げを覚えるキーは効き、ゲームが押している間だけ読むキーは何も起きないので効かない。
    pub(super) fn 押して離すと効くか(self) -> bool {
        match self {
            Self::キー(コード) => 台本に書けるキーLIST.iter().any(|(_, 組のコード, 読み方)| *組のコード == コード && *読み方 == キーの読み方::押し下げを覚える),
            Self::ボタン(_) => true,
        }
    }

    /// @explain 人がこのキーかボタンを押したときと同じ、エディターに行わせる操作。
    pub(super) fn to押す操作(self) -> 開発用の起動が行わせる操作 {
        match self {
            Self::キー(コード) => 開発用の起動が行わせる操作::メインのウインドウへのキーの操作(メインのウインドウへのキーの操作::押す(コード)),
            Self::ボタン(ボタン) => 開発用の起動が行わせる操作::メインのウインドウへの人の入力(メインのウインドウへの人の入力::マウスのボタンを押す(ボタン)),
        }
    }

    /// @explain 人がこのキーかボタンを離したときと同じ、エディターに行わせる操作。
    pub(super) fn to離す操作(self) -> 開発用の起動が行わせる操作 {
        match self {
            Self::キー(コード) => 開発用の起動が行わせる操作::メインのウインドウへのキーの操作(メインのウインドウへのキーの操作::離す(コード)),
            Self::ボタン(ボタン) => 開発用の起動が行わせる操作::メインのウインドウへの人の入力(メインのウインドウへの人の入力::マウスのボタンを離す(ボタン)),
        }
    }
}

// @coupled @explain ゲームがキーを読む読み方。押している間だけ読むキーは押下の継続を、押し下げを覚えるキーは押し下げが届いたことを、ゲームの1フレームぶん覚えて読む。
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
enum キーの読み方 {
    押している間だけ読む,
    押し下げを覚える,
}

// @explain 台本に書けるキーの名前と、winit のキーと、ゲームの読み方の組のlist。
const 台本に書けるキーLIST: [(&str, KeyCode, キーの読み方); 19] = [
    ("Enter", KeyCode::Enter, キーの読み方::押し下げを覚える),
    ("Escape", KeyCode::Escape, キーの読み方::押し下げを覚える),
    ("Space", KeyCode::Space, キーの読み方::押し下げを覚える),
    ("ArrowUp", KeyCode::ArrowUp, キーの読み方::押している間だけ読む),
    ("ArrowDown", KeyCode::ArrowDown, キーの読み方::押している間だけ読む),
    ("ArrowLeft", KeyCode::ArrowLeft, キーの読み方::押している間だけ読む),
    ("ArrowRight", KeyCode::ArrowRight, キーの読み方::押している間だけ読む),
    ("ShiftLeft", KeyCode::ShiftLeft, キーの読み方::押している間だけ読む),
    ("F4", KeyCode::F4, キーの読み方::押し下げを覚える),
    ("F5", KeyCode::F5, キーの読み方::押し下げを覚える),
    ("F6", KeyCode::F6, キーの読み方::押し下げを覚える),
    ("F7", KeyCode::F7, キーの読み方::押し下げを覚える),
    ("F8", KeyCode::F8, キーの読み方::押し下げを覚える),
    ("KeyW", KeyCode::KeyW, キーの読み方::押している間だけ読む),
    ("KeyA", KeyCode::KeyA, キーの読み方::押している間だけ読む),
    ("KeyS", KeyCode::KeyS, キーの読み方::押している間だけ読む),
    ("KeyD", KeyCode::KeyD, キーの読み方::押している間だけ読む),
    ("KeyQ", KeyCode::KeyQ, キーの読み方::押している間だけ読む),
    ("KeyE", KeyCode::KeyE, キーの読み方::押している間だけ読む),
];

// @explain 台本に書いたキーの名前に対応する winit のキーを探す。受け付けないキーの名前なら None を返す。
fn findキー(名前: &str) -> Option<KeyCode> {
    台本に書けるキーLIST.iter().find(|(組の名前, _, _)| *組の名前 == 名前).map(|(_, コード, _)| *コード)
}
