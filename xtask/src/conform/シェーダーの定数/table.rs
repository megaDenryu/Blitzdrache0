//! 突き合わせる定数の組の型と、領域ごとの台帳の束ね。担当するのは「どの領域の台帳が検査の対象か」だけである。
//! 検査の手順は親モジュールが持ち、どの宣言とどの宣言が同じ値でなければならないかは各領域の台帳が持つ。
//! 領域で分けるのは、定数を足すときに触るのがその領域の台帳1つになるようにするためである。

#[path = "table/atmosphere.rs"]
mod atmosphere;
#[path = "table/bloom.rs"]
mod bloom;
#[path = "table/cloth.rs"]
mod cloth;
#[path = "table/scene.rs"]
mod scene;
#[path = "table/xpbd計測.rs"]
mod xpbd計測;
#[path = "table/エディターのチャンクのソース.rs"]
mod エディターのチャンクのソース;
#[path = "table/エディターの起動の引数.rs"]
mod エディターの起動の引数;
#[path = "table/クラスタ多光源.rs"]
mod クラスタ多光源;
#[path = "table/スモークの計画.rs"]
mod スモークの計画;
#[path = "table/個体の変換.rs"]
mod 個体の変換;
#[path = "table/剛体.rs"]
mod 剛体;
#[path = "table/局所可視性.rs"]
mod 局所可視性;
#[path = "table/建物の格子のソース.rs"]
mod 建物の格子のソース;
#[path = "table/建物外形カタログ.rs"]
mod 建物外形カタログ;
#[path = "table/影の検証シーンの床.rs"]
mod 影の検証シーンの床;
#[path = "table/掃引の接近.rs"]
mod 掃引の接近;
#[path = "table/明るさの圧縮.rs"]
mod 明るさの圧縮;
#[path = "table/時間の刻み.rs"]
mod 時間の刻み;
#[path = "table/時間再構成.rs"]
mod 時間再構成;
#[path = "table/材質の視線の向き.rs"]
mod 材質の視線の向き;
#[path = "table/点光源の影.rs"]
mod 点光源の影;
#[path = "table/自動露出.rs"]
mod 自動露出;
#[path = "table/計算の班のスレッド.rs"]
mod 計算の班のスレッド;
#[path = "table/遠方環境.rs"]
mod 遠方環境;

/// 突き合わせる定数の組。正本の行と写しの行を、それぞれ宣言の前置きで見つける。
pub(super) struct 定数の組 {
    pub(super) 正本パス: &'static str,
    pub(super) 正本の前置き: &'static str,
    pub(super) 写しパス: &'static str,
    pub(super) 写しの前置き: &'static str,
}

/// 領域ごとの台帳。並びは検査の順にだけ効く。
pub(super) const 領域一覧: [&[定数の組]; 24] = [
    &atmosphere::定数一覧,
    &自動露出::定数一覧,
    &bloom::定数一覧,
    &建物の格子のソース::定数一覧,
    &建物外形カタログ::定数一覧,
    &cloth::定数一覧,
    &クラスタ多光源::定数一覧,
    &遠方環境::定数一覧,
    &エディターのチャンクのソース::定数一覧,
    &個体の変換::定数一覧,
    &点光源の影::定数一覧,
    &剛体::定数一覧,
    &scene::定数一覧,
    &掃引の接近::定数一覧,
    &時間再構成::定数一覧,
    &時間の刻み::定数一覧,
    &計算の班のスレッド::定数一覧,
    &xpbd計測::定数一覧,
    &エディターの起動の引数::定数一覧,
    &スモークの計画::定数一覧,
    &局所可視性::定数一覧,
    &材質の視線の向き::定数一覧,
    &明るさの圧縮::定数一覧,
    &影の検証シーンの床::定数一覧,
];
