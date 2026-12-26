import Foundation

func fib(_ n: Int) -> Int {
    if n <= 1 { return n }
    var a = 0
    var b = 1
    for _ in 2...n {
        let c = a + b
        a = b
        b = c
    }
    return b
}

let msg = "Hello from real ARM64 iOS Swift 6.4! fib(20) = \(fib(20))"
print(msg)
