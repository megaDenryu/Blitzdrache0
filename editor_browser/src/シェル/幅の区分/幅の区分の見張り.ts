import type { 購読の解除 } from '../../通信/index.ts'
import { 狭い画面の条件, type 幅の区分 } from './幅の区分.ts'

// 幅の区分を matchMedia で見張り、区分が変わったときだけ購読者へ知らせる。
// matchMedia は外から受け取り、グローバルの window を直に呼ばない。
export class 幅の区分の見張り {
    private readonly 狭いかの問い合わせ: MediaQueryList
    private readonly 購読者 = new Set<(区分: 幅の区分) => void>()

    constructor(matchMediaの実装: (条件: string) => MediaQueryList) {
        this.狭いかの問い合わせ = matchMediaの実装(狭い画面の条件)
        // change は条件の真偽が変わったとき(=区分が変わったとき)にだけ起きる。
        this.狭いかの問い合わせ.addEventListener('change', () => this.購読者に知らせる())
    }

    今の区分(): 幅の区分 {
        return this.狭いかの問い合わせ.matches ? '狭い' : '広い'
    }

    購読する(受け手: (区分: 幅の区分) => void): 購読の解除 {
        this.購読者.add(受け手)
        return () => this.購読者.delete(受け手)
    }

    private 購読者に知らせる(): void {
        const 区分 = this.今の区分()
        this.購読者.forEach((受け手) => 受け手(区分))
    }
}
