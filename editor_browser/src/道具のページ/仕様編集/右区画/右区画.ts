import { div, DivC, span } from 'sengen-ui'
import { 押せるボタン } from '../../../シェル/道具のページの契約/index.ts'
import type { 仕様シート素データ } from '../../../生成/仕様編集.ts'
import type { 仕様編集の操作係 } from '../操作/仕様編集の操作係.ts'
import type { コード生成の言語 } from '../編集モデル/コード生成/コード生成.ts'
import type { プレビューの種類, 仕様編集のページの状態 } from '../ページの状態/index.ts'
import { プレビューのタブバー } from './プレビューのタブバー.ts'
import { プレビューの本文を作る } from './プレビューの本文.ts'
import { コード表示のクラス, 右区画のクラス, 右区画の本体のクラス, 右区画の見出しのクラス, 畳んだ印 } from './style.css.ts'

interface 本文の元 {
    readonly シート: 仕様シート素データ | undefined
    readonly 種類: プレビューの種類
    readonly 言語: コード生成の言語
}

// 右区画とは、選んでいるシートのプレビュー(JSON と4つの言語のコード生成)を見せる、畳める区画のことである。
// 開閉・種類・言語の切り替えは見せ方だけを変える操作であり、ファイルは送らない。
// 本文は、畳んでいる間は作らず、シートと種類と言語が前に作ったときと同じなら作り直さない(入力のたびに生成器を回さないため)。
export class 右区画 extends DivC {
    private readonly 開閉のボタン = new 押せるボタン('')
    private readonly タブバー: プレビューのタブバー
    private readonly コード表示 = div({ class: コード表示のクラス })
    private 作った本文の元: 本文の元 | undefined

    constructor(
        private readonly 状態: 仕様編集のページの状態,
        操作: 仕様編集の操作係,
    ) {
        super({ class: 右区画のクラス })
        this.タブバー = new プレビューのタブバー(操作)
        this.開閉のボタン.onClick(() => 操作.右の区画の開閉を切り替える())
        this.childs([
            div({ class: 右区画の見出しのクラス }).childs([span({ text: 'プレビュー' }), this.開閉のボタン]),
            div({ class: 右区画の本体のクラス }).childs([this.タブバー, this.コード表示]),
        ])
    }

    映す(): void {
        const 見せ方 = this.状態.見せ方
        const 畳んでいるか = 見せ方.右の区画を畳んでいるか()
        this.toggleAttribute(畳んだ印.attribute, 畳んでいるか, 畳んだ印.value.畳んだ)
        this.開閉のボタン.setTextContent(畳んでいるか ? '開く' : '畳む')
        this.タブバー.映す(見せ方.プレビューの種類(), 見せ方.プレビューの言語())
        if (!畳んでいるか) this.本文を映す({ シート: this.状態.選んでいるシート(), 種類: 見せ方.プレビューの種類(), 言語: 見せ方.プレビューの言語() })
    }

    private 本文を映す(元: 本文の元): void {
        const 前 = this.作った本文の元
        if (前 !== undefined && 前.シート === 元.シート && 前.種類 === 元.種類 && 前.言語 === 元.言語) return
        this.作った本文の元 = 元
        this.コード表示.setTextContent(プレビューの本文を作る(元.シート, 元.種類, 元.言語))
    }
}
