//! probe
use ricemath_dimensional::reynolds;
use ricemath_dimensional::uncertain::Measured;
use ricemath_dimensional::reynolds_u;
#[test]
fn probe() {
    let plain = reynolds(998.2_f64, 1.5, 0.05, 0.001002).unwrap();
    let m = reynolds_u(Measured::exact(998.2_f64), Measured::new(1.5, 0.03).unwrap(), Measured::exact(0.05), Measured::exact(0.001002)).unwrap();
    println!("{plain} {} {} {:?}", m.value, m.std_dev, m.warning);
    let w = reynolds_u(Measured::exact(998.2_f64), Measured::new(1.5, 0.03).unwrap(), Measured::exact(0.05), Measured::new(0.001002,0.0006).unwrap()).unwrap();
    println!("{} {} {:?}", w.value, w.std_dev, w.warning);
    if let Some(x)=w.warning { println!("{x}"); }
}
