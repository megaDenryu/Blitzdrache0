import { div, type DivC } from 'sengen-ui'
import { 押せるボタン } from '../../../シェル/道具のページの契約/index.ts'
import { キー組み合わせを文字にする } from '../キー入力/キー組み合わせ.ts'
import { 押されたキーから組み合わせを読む } from '../キー入力/押されたキーから組み合わせを読む.ts'
import { 既定のキー割り当て } from '../キー割り当て/既定のキー割り当て.ts'
import { キーを割り当てる } from '../キー割り当て/キーを割り当てる.ts'
import { 端末のキー割り当てを消す, 端末のキー割り当てを変える } from '../キー割り当て/キー割り当ての控え.ts'
import { ショートカット操作の表示名 } from '../キー割り当て/ショートカット操作の一覧.ts'
import type { キー割り当て表, キー組み合わせ, ショートカットの操作, 物語編集のページの状態 } from '../ページの状態/index.ts'
import type { 開閉の持ち主 } from '../区画の出し方/開閉の持ち主.ts'
import { 重ねて出す区画 } from '../区画の出し方/重ねて出す区画.ts'
import { キー割り当ての行の並び } from './キー割り当ての行の並び.ts'
import { キー割り当ての中身のクラス, 知らせのクラス } from './style.css.ts'

// キー割り当ての区画とは、ショートカットの操作ごとのキー組み合わせを見せ、変えられるようにする、広い画面だけの重ねて出す区画のことである。狭い画面にはスマホのキーボードの操作が無いため、置かない。
// 変更ボタンを押すと待受になり、次に押されたキー組み合わせをその操作へ割り当てる(Esc で取り消す)。待受と知らせは、この区画だけが持つ画面の途中経過であり、ページの状態へは置かない。
// 割り当てたら、ページの状態の見せ方へ置き、この端末へ残す。既定へ戻すと、見せ方を未設定へ戻し、端末の控えを消す。
// 待受の間のキーは、ショートカットの受けが先にこの区画へ渡す(区画の中の要素のフォーカスに頼ると、行の文字を押した瞬間にキーが届かなくなるため)。
export class キー割り当ての区画 {
    readonly 部品: DivC
    private readonly 行の並び: キー割り当ての行の並び
    private readonly 提示: 重ねて出す区画
    private readonly 知らせ = div({ class: 知らせのクラス })
    private 待受中の操作: ショートカットの操作 | undefined
    private 知らせの文 = ''
    private 知らせの今 = ''

    constructor(private readonly 状態: 物語編集のページの状態) {
        const 持ち主: 開閉の持ち主 = {
            開いているか: () => 状態.見せ方.キー割り当ての区画を開いているか(),
            切り替える: () => 状態.見せ方.キー割り当ての区画の開閉を切り替える(),
        }
        this.行の並び = new キー割り当ての行の並び((操作) => this.待受を始める(操作))
        const 中身 = div({ class: キー割り当ての中身のクラス }).childs([
            this.知らせ,
            this.行の並び,
            new 押せるボタン('既定へ戻す').onClick(() => this.既定へ戻す()),
        ])
        this.提示 = new 重ねて出す区画('キー割り当て', 中身, 持ち主)
        this.部品 = this.提示
    }

    映す(): void {
        if (!this.状態.見せ方.キー割り当ての区画を開いているか()) this.待受を捨てる()
        this.提示.映す()
        this.行の並び.映す(this.今の表(), this.待受中の操作)
        if (this.知らせの今 === this.知らせの文) return
        this.知らせの今 = this.知らせの文
        this.知らせ.setTextContent(this.知らせの今)
    }

    // 待受の間だけ、キーを読んで true を返す。待受でなければ false を返し、ショートカットの受けが続きを扱う。
    キー入力を受け取ったか(キー: KeyboardEvent): boolean {
        const 操作 = this.待受中の操作
        if (操作 === undefined) return false
        キー.preventDefault()
        if (キー.key === 'Escape') {
            this.待受を終える('')
            return true
        }
        const 組み合わせ = 押されたキーから組み合わせを読む(キー)
        if (組み合わせ !== undefined) this.割り当てる(操作, 組み合わせ)
        return true
    }

    private 今の表(): キー割り当て表 {
        return this.状態.見せ方.キー割り当て() ?? 既定のキー割り当て
    }

    private 待受を始める(操作: ショートカットの操作): void {
        this.待受中の操作 = 操作
        this.知らせの文 = ''
        this.映す()
    }

    private 割り当てる(操作: ショートカットの操作, 組み合わせ: キー組み合わせ): void {
        const 結果 = キーを割り当てる(this.今の表(), 操作, 組み合わせ)
        switch (結果.種類) {
            case '割り当てた': {
                const 控えの結果 = 端末のキー割り当てを変える(操作, 組み合わせ)
                if (控えの結果.種類 === '衝突') {
                    this.待受を終える(衝突の知らせ(組み合わせ, 控えの結果.相手の操作))
                    return
                }
                this.状態.見せ方.キー割り当てを置く(結果.表)
                this.待受を終える('')
                return
            }
            case '衝突':
                this.待受を終える(衝突の知らせ(組み合わせ, 結果.相手の操作))
                return
            case '修飾キーが要る':
                this.待受を終える('Ctrl か Alt を押しながらの組み合わせにする(本文の文字を打つ操作と区別できないため)')
                return
        }
    }

    private 既定へ戻す(): void {
        this.状態.見せ方.キー割り当てを置く(undefined)
        端末のキー割り当てを消す()
        this.待受を終える('')
    }

    private 待受を終える(知らせ: string): void {
        this.待受中の操作 = undefined
        this.知らせの文 = 知らせ
        this.映す()
    }

    private 待受を捨てる(): void {
        this.待受中の操作 = undefined
        this.知らせの文 = ''
    }
}

function 衝突の知らせ(組み合わせ: キー組み合わせ, 相手の操作: ショートカットの操作): string {
    return `${キー組み合わせを文字にする(組み合わせ)} は「${ショートカット操作の表示名(相手の操作)}」に割り当て済みである`
}
