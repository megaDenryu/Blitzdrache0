import { div, type DivC } from 'sengen-ui'
import { 広い画面のクラス, 広い画面の右のクラス, 広い画面の見出しのクラス, 広い画面の左のクラス } from './style.css.ts'
import type { シェルの部品 } from './シェルの部品.ts'

// 広い画面は、左にエクスプローラー、右にファイルタブバーとツールバーと開いているファイルを置く。
export function 広い画面を組み立てる(部品: シェルの部品): DivC {
    部品.ファイルタブバー.向きを置く('横')
    return (
        div({ class: 広い画面のクラス }).childs([
            div({ class: 広い画面の左のクラス }).child(部品.エクスプローラー),
            div({ class: 広い画面の右のクラス }).childs([
                div({ class: 広い画面の見出しのクラス }).childs([部品.ファイルタブバー, 部品.ツールバー]),
                部品.ファイルの領域])])
    )
}
