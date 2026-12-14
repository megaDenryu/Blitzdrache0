import { div, DivC } from 'sengen-ui'
import type { 動機の素データ } from '../../../生成/人物定義.ts'
import type { 文字の欄の変更先 } from '../操作/index.ts'
import type { 人物定義のページの状態 } from '../ページの状態/index.ts'
import { 高い枠のクラス } from '../文字の欄/style.css.ts'
import { 見出し付きの一行欄 } from '../文字の欄/見出し付きの一行欄.ts'
import { 見出し付きの複数行欄 } from '../文字の欄/見出し付きの複数行欄.ts'
import { 区画の枠のクラス } from '../共通/区画の枠.css.ts'
import { 区画の見出しのクラス } from './style.css.ts'
import { 動機の欄 } from './動機の欄.ts'

const 設定の変更先: 文字の欄の変更先 = { 種類: '設定' }
const 口調の変更先: 文字の欄の変更先 = { 種類: '口調' }
const 劇薬の種の変更先: 文字の欄の変更先 = { 種類: '劇薬の種' }

// プロフィールの欄とは、人物の設定・口調・劇薬の種・動機を書く欄のことである。どれも省いてよく、空にすると書かないことになる。劇薬の種は改行を含められない。
export class プロフィールの欄 extends DivC {
    private readonly 設定の欄: 見出し付きの複数行欄
    private readonly 口調の欄: 見出し付きの複数行欄
    private readonly 劇薬の種の欄: 見出し付きの一行欄
    private readonly 動機の欄: 動機の欄

    constructor(状態: 人物定義のページの状態) {
        super({ class: 区画の枠のクラス })
        this.設定の欄 = new 見出し付きの複数行欄(状態, '設定', '人物の設定。改行を含んでよい', 高い枠のクラス)
        this.口調の欄 = new 見出し付きの複数行欄(状態, '口調', '話し方。改行を含んでよい')
        this.劇薬の種の欄 = new 見出し付きの一行欄(状態, '劇薬の種', 'ほのめかす秘密の種(1行)')
        this.動機の欄 = new 動機の欄(状態)
        this.childs([div({ class: 区画の見出しのクラス, text: 'プロフィール' }), this.設定の欄, this.口調の欄, this.劇薬の種の欄, this.動機の欄])
    }

    映す(動機: 動機の素データ | null): void {
        this.設定の欄.映す(設定の変更先)
        this.口調の欄.映す(口調の変更先)
        this.劇薬の種の欄.映す(劇薬の種の変更先)
        this.動機の欄.映す(動機)
    }
}
