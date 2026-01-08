use std::collections::HashMap;

pub(crate) struct OrderFuser;
impl OrderFuser {
    pub(crate) fn fuse(mut data: Vec<u8>) -> Vec<u8> {
        let size = data.len() % 10;
        data.rotate_left(size);
        for chunk in data.chunks_mut(INDEXS.len()) {
            do_order(chunk, INDEXS.to_vec());
        }
        data
    }

    pub(crate) fn unfuse(mut data: Vec<u8>) -> Vec<u8> {
        for chunk in data.chunks_mut(INDEXS.len()) {
            let len = chunk.len();
            do_order(chunk, get_unfuse_indexs(len));
        }
        let size = data.len() % 10;
        data.rotate_right(size);
        data
    }
}

const INDEXS: [u8; 10] = [2, 6, 8, 7, 3, 9, 5, 1, 4, 0];

///对data应用排序规则
#[inline]
fn do_order(data: &mut [u8], indexs: Vec<u8>) {
    let data_map: HashMap<usize, u8> = data.iter().enumerate().map(|(i, v)| (i, *v)).collect();
    let len = data.len();
    let indexs: Vec<u8> = indexs.into_iter().filter(|v| (*v as usize) < len).collect();
    for i in 0..len {
        let index = indexs[i];
        data[index as usize] = *data_map.get(&i).unwrap();
    }
}

///获取逆排序规则
#[inline]
fn get_unfuse_indexs(len: usize) -> Vec<u8> {
    let indexs: [u8; 10] = [0, 1, 2, 3, 4, 5, 6, 7, 8, 9];
    let mut indexs: Vec<u8> = indexs.into_iter().filter(|v| (*v as usize) < len).collect();
    do_order(&mut indexs, INDEXS.to_vec());
    indexs
}

#[cfg(test)]
mod tests {

    use super::*;

    #[test]
    fn test_order() {
        let data0 = "1234 5678910中".as_bytes().to_vec();
        println!("{:?}", data0);
        println!("{:?}", INDEXS);
        println!("{:?}", get_unfuse_indexs(10));
        let data = OrderFuser::fuse(data0.clone());
        println!("{:?}", data);
        println!("{:?}", OrderFuser::unfuse(data.clone()));
        assert_eq!(data0, OrderFuser::unfuse(data.clone()))
    }
}
