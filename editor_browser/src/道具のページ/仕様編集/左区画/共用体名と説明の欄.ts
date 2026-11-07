import { div, DivC, label } from 'sengen-ui'
import type { 仕様データの素データ, 仕様シート素データ } from '../../../生成/仕様編集.ts'
import { 共用体名の欄 } from '../文字の欄/共用体名の欄.ts'
import { 説明の欄 } from '../文字の欄/説明の欄.ts'
import { 文字の欄 } from '../文字の欄/文字の欄.ts'
import type { 仕様編集のページの状態 } from '../ページの状態/index.ts'
import { ラベルのクラス } from '../style.css.ts'
import { 入力のまとまりのクラス, 入力の並びのクラス } from './style.css.ts'

// 共用体名と説明の欄とは、選んでいるシートの判別共用体名と仕様説明の2つの文字の欄を並べた部品のことである。
export class 共用体名と説明の欄 extends DivC {
    private readonly 共用体名: 文字の欄
    private readonly 説明: 文字の欄

    constructor(状態: 仕様編集のページの状態) {
        super({ class: 入力の並びのクラス })
        this.共用体名 = new 文字の欄(状態)
        this.説明 = new 文字の欄(状態)
        this.childs([
            div({ class: 入力のまとまりのクラス }).childs([label({ class: ラベルのクラス, text: '判別共用体名' }), this.共用体名]),
            div({ class: 入力のまとまりのクラス }).childs([label({ class: ラベルのクラス, text: '仕様説明' }), this.説明]),
        ])
    }

    映す(シート: 仕様シート素データ, ファイル: 仕様データの素データ): void {
        this.共用体名.映す(new 共用体名の欄(シート.id), ファイル)
        this.説明.映す(new 説明の欄(シート.id), ファイル)
    }
}
