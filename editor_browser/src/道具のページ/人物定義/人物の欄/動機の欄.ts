import { div, DivC } from 'sengen-ui'
import type { 動機の素データ } from '../../../生成/人物定義.ts'
import type { 文字の欄の変更先 } from '../操作/index.ts'
import type { 人物定義のページの状態 } from '../ページの状態/index.ts'
import { 見出し付きの複数行欄 } from '../文字の欄/見出し付きの複数行欄.ts'
import { 動機の枠のクラス, 行の見出しのクラス } from './style.css.ts'
import { 変える手の行の列 } from './変える手の行の列.ts'
import { 変える手を足す欄 } from './変える手を足す欄.ts'

const 核の変更先: 文字の欄の変更先 = { 種類: '動機の核' }

// 動機の欄とは、人物が何のために動くかを書く欄のことである。1つの核と、核を場面に応じて変える手(3種類まで)でできている。
// 核を空にすると動機ごと書かないことになる。変える手が残っているときは、エディターが断る(シェルのお知らせ欄に理由が出る)。
export class 動機の欄 extends DivC {
    private readonly 核の欄: 見出し付きの複数行欄
    private readonly 手の行の列: 変える手の行の列
    private readonly 足す欄: 変える手を足す欄

    constructor(状態: 人物定義のページの状態) {
        super({ class: 動機の枠のクラス })
        this.核の欄 = new 見出し付きの複数行欄(状態, '動機の核', '動機を一言で表す文。省いてよい')
        this.手の行の列 = new 変える手の行の列(状態)
        this.足す欄 = new 変える手を足す欄(状態)
        this.childs([this.核の欄, div({ class: 行の見出しのクラス, text: '変える手' }), this.手の行の列, this.足す欄])
    }

    映す(動機: 動機の素データ | null): void {
        const 手List = 動機?.変える手list ?? []
        this.核の欄.映す(核の変更先)
        this.手の行の列.映す(手List)
        this.足す欄.映す(手List.map((手) => 手.種類), 動機 !== null)
    }
}
