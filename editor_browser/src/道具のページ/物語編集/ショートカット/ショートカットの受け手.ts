import { type DivC, DocumentBodyC } from 'sengen-ui'
import { 押されたキーから組み合わせを読む } from '../キー入力/押されたキーから組み合わせを読む.ts'
import { 変換中のキーか } from '../キー入力/変換中のキーか.ts'
import { 既定のキー割り当て } from '../キー割り当て/既定のキー割り当て.ts'
import { 割り当てられた操作を探す } from '../キー割り当て/キーを割り当てる.ts'
import type { 物語編集のページの状態 } from '../ページの状態/index.ts'
import { ショートカットを実行する } from './ショートカットを実行する.ts'

// ショートカットの受け手の設定とは、ショートカットの受け手を置く配置によって決まる、2つの違いのことである。
// 重ねて出す区画を持つ配置(広い画面)は、区画が開いている間、Escape で閉じるだけにする。先に受けるは、キー割り当ての区画がキー入力待ちの間にキーを読むために使う。
export interface ショートカットの受け手の設定 {
    readonly 重ねて出す区画を持つか: boolean
    readonly 先に受ける?: (キー: KeyboardEvent) => boolean
}

// ショートカットの受け手とは、キーボードのキーをページの body で受け、キー割り当て表に合う操作を実行する係のことである。
// キーはフォーカスの位置に依存しないように body で受ける。画面の部品で受けると、何もフォーカスしていないときにキーが届かない。
// ただし、フォーカスが body 以外の要素にあり、その要素がページの根の外(シェルのエクスプローラーの入力欄など)なら、素通しする。ページの根の中から来たキーは、根で受けた印を付けて見分ける。
// 配置を作るときに作り、片付けるときに片付ける(body のキーの聞き取りを外す)。日本語入力の変換中のキーは受けない。
export class ショートカットの受け手 {
    private readonly 本体 = new DocumentBodyC()
    private readonly 聞き取り = (キー: KeyboardEvent): void => this.キーを受ける(キー)
    private readonly ページの中のキー = new WeakSet<KeyboardEvent>()
    private readonly 根の聞き取り = (キー: KeyboardEvent): void => {
        this.ページの中のキー.add(キー)
    }

    constructor(
        private readonly 状態: 物語編集のページの状態,
        private readonly 設定: ショートカットの受け手の設定,
        private readonly ページの根: DivC,
    ) {
        this.ページの根.addTypedEventListener('keydown', this.根の聞き取り)
        this.本体.addTypedEventListener('keydown', this.聞き取り)
    }

    片付ける(): void {
        this.本体.removeTypedEventListener('keydown', this.聞き取り)
        this.ページの根.removeTypedEventListener('keydown', this.根の聞き取り)
    }

    private キーを受ける(キー: KeyboardEvent): void {
        if (!this.ページに向けたキーか(キー)) return
        if (変換中のキーか(キー)) return
        if (this.設定.先に受ける?.(キー) === true) return
        if (this.設定.重ねて出す区画を持つか && this.重ねて出している区画を扱った(キー)) return
        const 組み合わせ = 押されたキーから組み合わせを読む(キー)
        if (組み合わせ === undefined) return
        const 操作 = 割り当てられた操作を探す(this.状態.見せ方.キー割り当て() ?? 既定のキー割り当て, 組み合わせ)
        if (操作 === undefined) return
        キー.preventDefault()
        ショートカットを実行する(操作, this.状態)
    }

    // フォーカスが無い(body)か、ページの根の中なら true を返す。根の外の要素にフォーカスがあれば false を返す。
    private ページに向けたキーか(キー: KeyboardEvent): boolean {
        const 押された場所 = キー.target
        if (!(押された場所 instanceof HTMLElement) || 押された場所 === document.body) return true
        return this.ページの中のキー.has(キー)
    }

    // 重ねて出している区画が開いている間は、ショートカットを効かせず、Escape で閉じるだけにする。扱ったら(区画が開いていたら)true を返す。
    private 重ねて出している区画を扱った(キー: KeyboardEvent): boolean {
        const 見せ方 = this.状態.見せ方
        if (見せ方.キー割り当ての区画を開いているか()) {
            if (キー.key === 'Escape') 見せ方.キー割り当ての区画の開閉を切り替える()
            return true
        }
        if (見せ方.登場人物の区画を開いているか()) {
            // キーで閉じると入力欄の blur が起きないため、打っていた名前を先に確定する。
            if (キー.key === 'Escape') {
                this.状態.入力中の下書きを全部確定する()
                見せ方.登場人物の区画の開閉を切り替える()
            }
            return true
        }
        return false
    }
}
