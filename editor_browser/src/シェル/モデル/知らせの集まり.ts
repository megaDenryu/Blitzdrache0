const 知らせの表示時間 = 10_000

// 知らせの集まりは、同じ文が続いても別の知らせとして保持し、それぞれを表示時間の後に消す。
export class 知らせの集まり {
    private readonly 知らせ = new Map<symbol, { readonly 文: string; readonly 予約: ReturnType<typeof setTimeout> }>()

    constructor(private readonly 変化の知らせ先: () => void) {}

    追加する(文: string): void {
        const 番号 = Symbol()
        const 予約 = setTimeout(() => {
            if (this.知らせ.delete(番号)) this.変化の知らせ先()
        }, 知らせの表示時間)
        this.知らせ.set(番号, { 文, 予約 })
        this.変化の知らせ先()
    }

    // 同じ文が表示中なら足さない。つなぎ直しのたびに同じ知らせが積まれないようにするためである。
    同じ文がなければ追加する(文: string): void {
        if ([...this.知らせ.values()].some((知らせ) => 知らせ.文 === 文)) return
        this.追加する(文)
    }

    全部を消す(): void {
        if (this.知らせ.size === 0) return
        this.知らせ.forEach(({ 予約 }) => clearTimeout(予約))
        this.知らせ.clear()
        this.変化の知らせ先()
    }

    文List(): readonly string[] {
        return [...this.知らせ.values()].map(({ 文 }) => 文)
    }
}
