import { div, DivC } from 'sengen-ui'
import type { 会話の種類の素データKind } from '../../../生成/人物定義.ts'
import type { 人物定義のページの状態 } from '../ページの状態/index.ts'
import { 区画の枠のクラス } from '../共通/区画の枠.css.ts'
import type { 会話の列の内容 } from './会話の列の内容.ts'
import { 会話の行の欄の列 } from './会話の行の欄の列.ts'
import { 行を足す欄 } from './行を足す欄.ts'
import { 列の見出しのクラス, 説明のクラス } from './style.css.ts'

// 会話の列とは、選んでいる場面の会話1つ(最初の会話か、もう一度話すときの会話)の、見出しと説明と行の欄の列と行を足す欄を組んだ部品のことである。
export class 会話の列 extends DivC {
    private readonly 行の欄の列: 会話の行の欄の列
    private readonly 足す欄: 行を足す欄

    constructor(状態: 人物定義のページの状態, 会話の種類: 会話の種類の素データKind, 説明: string) {
        super({ class: 区画の枠のクラス })
        this.行の欄の列 = new 会話の行の欄の列(状態, 会話の種類)
        this.足す欄 = new 行を足す欄(状態, 会話の種類)
        this.childs([div({ class: 列の見出しのクラス, text: 会話の種類 }), div({ class: 説明のクラス, text: 説明 }), this.行の欄の列, this.足す欄])
    }

    映す(内容: 会話の列の内容): void {
        this.行の欄の列.映す(内容)
        this.足す欄.映す(内容)
    }

    表示するかを決める(表示する: boolean): this {
        return this.toggleAttribute('hidden', !表示する, '')
    }
}
