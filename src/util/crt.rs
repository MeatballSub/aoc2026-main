use std::mem::replace;

fn mul_inv(a: i64, b: i64) -> i64 {
    if b == 1 {
        return 1;
    }

    let mut a1 = a;
    let mut b1 = b;
    let mut x0: i64 = 0;
    let mut x1: i64 = 1;

    while a1 > 1 {
        let q = a1 / b1;
        let tmp_b = a1.rem_euclid(b1);
        a1 = replace(&mut b1, tmp_b);
        let tmp_x = x1 - q * x0;
        x1 = replace(&mut x0, tmp_x);
    }

    if x1 < 0 { x1 + b } else { x1 }
}

pub fn crt(nums: &[i64], remainders: &[i64]) -> i64 {
    let product: i64 = nums.iter().product();

    nums.iter()
        .zip(remainders.iter())
        .fold(0, |acc, (num, remainder)| {
            let num_product = product / num;
            let num_inverse = mul_inv(num_product, *num);
            acc + remainder * num_product * num_inverse
        })
        .rem_euclid(product)
}
