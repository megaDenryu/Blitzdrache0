// シートの識別子を、ブラウザで新しく発行する。16進に直した乱数を付ける。
// crypto.randomUUID を使わないのは、HTTPS か localhost でしか定義されず、スマホが IP アドレスへ http でつなぐ形で落ちるためである。
export function シート識別子を発行する(): string {
    const 乱数 = crypto.getRandomValues(new Uint8Array(8))
    return `sheet_${Array.from(乱数, (バイト) => バイト.toString(16).padStart(2, '0')).join('')}`
}
