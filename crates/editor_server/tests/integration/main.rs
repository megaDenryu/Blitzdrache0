//! 編集サーバーの統合試験一式。担当するのは、`mod`の列でこのフォルダの試験を1本の実行ファイルへ束ねることだけである。
//!
//! `tests/`の直下へ.rsファイルを置くと、Cargoはその1ファイルごとに独立した実行ファイルを組み立て、
//! 実行ファイル1本ごとに、その実行ファイルが使う依存クレートすべてぶんのデバッグ情報を付ける。実行ファイルの本数が増えれば
//! デバッグ情報の総量も増える。ファイルを責務で分ける原則を保ったまま
//! 実行ファイルを1本に保つため、分割の単位をこのフォルダにしている(参照: CLAUDE.md「ファイル・関数の分割」)。
//!
//! 試験の共通の段取り(一時プロジェクト・ルーターの組み立て・保管庫の組み立て・手本)は`common`が持つ。
//!
//! 束ねる前は試験のファイル1つ1つが実行ファイルの根であり、各ファイルの先頭に書いた`#![allow(non_snake_case)]`が
//! その実行ファイル全体に効いていた。束ねた後はこのファイルが根になるため、同じ緩めをここへ置く。
//! 日本語の識別子に大文字のASCIIが混じるとRustの命名規則の警告が出るためである。

#![allow(non_snake_case)]

#[path = "建物の格子の経路tests.rs"]
mod 建物の格子の経路tests;
#[path = "建物の格子の保存の失敗tests.rs"]
mod 建物の格子の保存の失敗tests;
#[path = "建物外形カタログの契約tests.rs"]
mod 建物外形カタログの契約tests;
#[path = "建物外形カタログの経路tests.rs"]
mod 建物外形カタログの経路tests;
#[path = "チャンクの格子の経路tests.rs"]
mod チャンクの格子の経路tests;
#[path = "チャンクの高さ場のマザーからの切り抜きtests.rs"]
mod チャンクの高さ場のマザーからの切り抜きtests;
#[path = "チャンクの高さ場のマザーからの切り抜きの書き出しtests.rs"]
mod チャンクの高さ場のマザーからの切り抜きの書き出しtests;
#[path = "チャンクの保管の往復tests.rs"]
mod チャンクの保管の往復tests;
#[path = "チャンクの構造の建物の経路tests.rs"]
mod チャンクの構造の建物の経路tests;
#[path = "チャンクの構造の経路tests.rs"]
mod チャンクの構造の経路tests;
mod common;
#[path = "契約の鮮度tests.rs"]
mod 契約の鮮度tests;
#[path = "エディターの世界の格子の建物の焼き込みtests.rs"]
mod エディターの世界の格子の建物の焼き込みtests;
#[path = "エディターの世界の散布の焼き込みtests.rs"]
mod エディターの世界の散布の焼き込みtests;
#[path = "旧版の構造の変換tests.rs"]
mod 旧版の構造の変換tests;
#[path = "旧版の構造の上書きtests.rs"]
mod 旧版の構造の上書きtests;
#[path = "散布なしの旧版の構造tests.rs"]
mod 散布なしの旧版の構造tests;
#[path = "マテリアル台帳の経路tests.rs"]
mod マテリアル台帳の経路tests;
#[path = "マテリアル台帳の保管の往復tests.rs"]
mod マテリアル台帳の保管の往復tests;
#[path = "楽曲の打点のコマンドtests.rs"]
mod 楽曲の打点のコマンドtests;
#[path = "楽曲のパターンのコマンドtests.rs"]
mod 楽曲のパターンのコマンドtests;
#[path = "楽曲のパターンの小節数のコマンドtests.rs"]
mod 楽曲のパターンの小節数のコマンドtests;
#[path = "楽曲の節のコマンドtests.rs"]
mod 楽曲の節のコマンドtests;
#[path = "楽曲の曲とトラックのコマンドtests.rs"]
mod 楽曲の曲とトラックのコマンドtests;
#[path = "楽曲の経路tests.rs"]
mod 楽曲の経路tests;
#[path = "楽曲の保管の往復tests.rs"]
mod 楽曲の保管の往復tests;
#[path = "楽曲の保管の版の移行tests.rs"]
mod 楽曲の保管の版の移行tests;
#[path = "楽曲の基本の検証tests.rs"]
mod 楽曲の基本の検証tests;
#[path = "楽曲のパターンの検証tests.rs"]
mod 楽曲のパターンの検証tests;
#[path = "楽曲のコード進行の検証tests.rs"]
mod 楽曲のコード進行の検証tests;
#[path = "楽曲のトラックの検証tests.rs"]
mod 楽曲のトラックの検証tests;
#[path = "楽曲の値の範囲の契約tests.rs"]
mod 楽曲の値の範囲の契約tests;
#[path = "見下ろし図の下書きの構造tests.rs"]
mod 見下ろし図の下書きの構造tests;
#[path = "プロジェクト情報の経路tests.rs"]
mod プロジェクト情報の経路tests;
#[path = "ソースアセットの書き出しの建物の境界tests.rs"]
mod ソースアセットの書き出しの建物の境界tests;
#[path = "ソースアセットの書き出しの失敗の境界tests.rs"]
mod ソースアセットの書き出しの失敗の境界tests;
#[path = "ソースアセットの書き出しの幾何tests.rs"]
mod ソースアセットの書き出しの幾何tests;
#[path = "ソースアセットの書き出しの境界tests.rs"]
mod ソースアセットの書き出しの境界tests;
#[path = "ソースアセットの書き出しの散布の境界tests.rs"]
mod ソースアセットの書き出しの散布の境界tests;
#[path = "ソースアセットの書き出しの地表の層の境界tests.rs"]
mod ソースアセットの書き出しの地表の層の境界tests;
#[path = "大域世界の高さ場の経路tests.rs"]
mod 大域世界の高さ場の経路tests;
#[path = "大域世界の保管の往復tests.rs"]
mod 大域世界の保管の往復tests;
#[path = "大域世界の構造の経路tests.rs"]
mod 大域世界の構造の経路tests;
