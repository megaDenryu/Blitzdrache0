import type { 送る操作 } from './送る操作.ts'

// 送信の列とは、利用者の操作を積んだ順に取り出し、送っている途中の操作1つを覚えておくもののことである。
// 同じ欄の同じ文の確定が、列に待っているか送っている途中なら積まない(change と blur の両方が確定を求めても、同じ文を重ねて送らないため)。
export class 送信の列 {
    private readonly 待ち: 送る操作[] = []
    private 処理中の操作: 送る操作 | undefined

    待っているか(): boolean {
        return this.待ち.length > 0
    }

    // 積んだら true を返す。同じ確定を抱えていて積まなかったら false を返す。
    積む(操作: 送る操作): boolean {
        if (this.同じ確定を抱えているか(操作)) return false
        this.待ち.push(操作)
        return true
    }

    // 先頭の操作を取り出し、処理中にする。待っている操作が無ければ undefined を返す。
    取る(): 送る操作 | undefined {
        this.処理中の操作 = this.待ち.shift()
        return this.処理中の操作
    }

    処理を終える(): void {
        this.処理中の操作 = undefined
    }

    private 同じ確定を抱えているか(操作: 送る操作): boolean {
        if (操作.種類 !== '文字の欄の確定') return false
        const { 変更先, 文 } = 操作
        const 同じ確定か = (抱えた: 送る操作 | undefined): boolean =>
            抱えた?.種類 === '文字の欄の確定' && 抱えた.変更先.鍵 === 変更先.鍵 && 抱えた.文 === 文
        return 同じ確定か(this.処理中の操作) || this.待ち.some(同じ確定か)
    }
}
