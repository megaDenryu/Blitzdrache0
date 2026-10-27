import type { コード生成の言語 } from '../編集モデル/コード生成/コード生成.ts'
import type { メディア種別 } from '../編集モデル/メディア種別.ts'

export type プレビューの種類 = 'json' | 'コード生成'

export type モーダルの状態 = { readonly 表示中: false } | { readonly 表示中: true; readonly 種別: メディア種別; readonly url: string }

// 見せ方の状態とは、文書の中身ではなく、仕様編集の画面をどう見せているか(選んでいるシート・右の区画・プレビュー・横スクロール・モーダル)だけを持つ値のことである。
// 選んでいるシートは並びの位置でなく識別子で持つ。識別子に当たるシートが文書に無ければ、画面は先頭のシートを選んでいるものとして扱う。
// 見せ方が変わるたびに、ページの状態の購読者へ知らせる。
export class 見せ方の状態 {
    private 選んでいるシートの識別子の今: string | undefined
    private 右の区画を畳んでいるかの今 = false
    private プレビューの種類の今: プレビューの種類 = 'json'
    private プレビューの言語の今: コード生成の言語 = 'ts'
    private 横スクロールが有効かの今 = true
    private モーダルの今: モーダルの状態 = { 表示中: false }

    constructor(private readonly 変化の知らせ先: () => void) {}

    選んでいるシートの識別子(): string | undefined {
        return this.選んでいるシートの識別子の今
    }

    右の区画を畳んでいるか(): boolean {
        return this.右の区画を畳んでいるかの今
    }

    プレビューの種類(): プレビューの種類 {
        return this.プレビューの種類の今
    }

    プレビューの言語(): コード生成の言語 {
        return this.プレビューの言語の今
    }

    横スクロールが有効か(): boolean {
        return this.横スクロールが有効かの今
    }

    モーダル(): モーダルの状態 {
        return this.モーダルの今
    }

    シートを選ぶ(識別子: string): void {
        this.選んでいるシートの識別子の今 = 識別子
        this.変化の知らせ先()
    }

    右の区画の開閉を切り替える(): void {
        this.右の区画を畳んでいるかの今 = !this.右の区画を畳んでいるかの今
        this.変化の知らせ先()
    }

    プレビューの種類を置く(種類: プレビューの種類): void {
        this.プレビューの種類の今 = 種類
        this.変化の知らせ先()
    }

    プレビューの言語を置く(言語: コード生成の言語): void {
        this.プレビューの言語の今 = 言語
        this.変化の知らせ先()
    }

    横スクロールを切り替える(): void {
        this.横スクロールが有効かの今 = !this.横スクロールが有効かの今
        this.変化の知らせ先()
    }

    モーダルを開く(種別: メディア種別, url: string): void {
        this.モーダルの今 = { 表示中: true, 種別, url }
        this.変化の知らせ先()
    }

    モーダルを閉じる(): void {
        this.モーダルの今 = { 表示中: false }
        this.変化の知らせ先()
    }
}
