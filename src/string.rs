
#[derive(PartialEq, Eq, Debug, Clone)]
pub struct CharString {
    chars: Vec<char>,
    _ptr: usize
}

impl CharString {
    pub fn new(chars: Vec<char>) -> Self {
        Self { chars , _ptr: usize::max_value()}
    }
    pub fn get(&self, i: usize) -> Result<char, String> {
        if i < self.len() {
            return Ok(self.chars[i])
        }
        let len = self.len();
        Err(format!("{i} is out of range (len() = {len}"))
    } 
    pub fn slice(&self, start: usize, end: usize) -> Result<Self, String> {
        if start <= end && end <= self.len() {
            return Ok(Self::new(Vec::from(&self.chars[start..end])))
        }
        Err(format!("Slice [{start}..{end}] not avaible for len()={}", self.len()))
    }
    pub fn slice_inclusive(&self, start: usize, end: usize) -> Result<Self, String> {
        if start <= end && end < self.len() {
            return Ok(Self::new(Vec::from(&self.chars[start..=end])))
        }
        Err(format!("Slice [{start}..={end}] not avaible for len()={}", self.len()))
    }
    pub fn slice_to_ptr(&self, start: usize) -> Result<Self, String> {
        if self._ptr > 0 && self._ptr <= self.len() {
            self.slice(start, self._ptr)
        } else {
            let ptr = self._ptr;
            Err(format!("ptr is {ptr}"))
        }
        
    }
    
    pub fn ptr(&self) -> usize { self._ptr }
    pub fn len(&self) -> usize {
        self.chars.len()
    }
    pub fn starts_with(&self, ch: char) -> bool {
        if self.chars.len() < 1 { return false };
        self.chars[0] == ch
    }
    pub fn rollback(&mut self) -> Result<(), String> {
        if self._ptr == 0 {
            let ptr = self._ptr;
            Err(format!("ptr is {ptr}, can`t rollback"))
        } else {
            Ok(self._ptr -= 1)
        }
    }
    pub fn push(&mut self, ch: char) -> () {
        self.chars.push(ch)
    }
}

impl From<String> for CharString {
    fn from(s: String) -> Self {
        Self::new(s.chars().collect())
    }
}
impl From<&str> for CharString {
    fn from(s: &str) -> Self {
        Self::new(s.chars().collect())
    }
}

impl From<CharString> for String {
    fn from(s: CharString) -> Self {
        let mut new_string = String::new();
        for ch in s.chars {
            new_string.push(ch)
        }
        new_string
    }
}

impl Iterator for CharString {
    type Item = char;

    fn next(&mut self) -> Option<Self::Item> {
        if self._ptr == usize::MAX {
            self._ptr = 0;
            Some(self.chars[self._ptr])
        } else {
            self._ptr += 1;
            if self._ptr < self.len() {
                Some(self.chars[self._ptr])
            } else {
                None
            }
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;


    #[test]
    fn create_string() {
        assert_eq!(CharString::from("qwerty"), CharString { chars: vec!['q', 'w', 'e', 'r', 't', 'y'] , _ptr: 0})
    }
    #[test]
    fn get_char() {
        let string = CharString::from("qwerty");
        assert_eq!(string.get(1).unwrap(), 'w');
        assert!(match string.get(6) {
            Ok(_) => {false}, Err(_) => {true}
        });
    }
    #[test]
    fn get_slice() {
        let string = CharString::from("qwerty");
        assert_eq!(string.slice(1, 4).unwrap(), CharString::from("wer"));
        assert_eq!(string.slice(0, 6).unwrap(), string);
        assert_eq!(string.slice(2, 7), Err("Slice [2..7] not avaible for len()=6".to_string()));
    }
    #[test]
    fn incl_slice() {
        let string = CharString::from("qwerty");
        assert_eq!(string.slice_inclusive(0, 2).unwrap(), CharString::from("qwe"));
        assert_eq!(string.slice_inclusive(0, 5).unwrap(), string);
        assert!(match string.slice_inclusive(0, 6) {
            Ok(_) => false,
            Err(_) => true
        });
    }
    #[test]
    fn test_iter() {
        let mut string = CharString::from("qwerty");
        assert_eq!(string.next().unwrap(), 'q');
        assert_eq!(string.next().unwrap(), 'w');
        assert_eq!(string.next().unwrap(), 'e');
        assert_eq!(string.next().unwrap(), 'r');
        assert_eq!(string.next().unwrap(), 't');
        assert_eq!(string.next().unwrap(), 'y');
        assert_eq!(string.next(), None);
    }
}
