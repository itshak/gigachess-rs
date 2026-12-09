use gigachess::{Board,Move,see::{self,ExchangeMode,MaterialValues}};
#[no_mangle]
#[inline(never)]
pub fn review_see(b:&Board,m:Move)->Option<i32>{see::evaluate(b,m,MaterialValues::default(),ExchangeMode::Legal)}
#[no_mangle]
#[inline(never)]
pub fn review_gen(b:&Board)->arrayvec::ArrayVec<Move,256>{b.legal_moves()}
#[no_mangle]
#[inline(never)]
pub fn review_apply(b:&mut Board,m:Move){b.make_move_unchecked(m);}
fn main(){let mut b=std::hint::black_box(Board::startpos());let m=review_gen(&b)[0];std::hint::black_box(review_see(&b,m));review_apply(&mut b,m);std::hint::black_box(b);}
