pub struct Params{
    pub n: u16, // number of guardians, total nodes in the system would be n+1 i.e. n guardians and 1 key owner
    pub t: u16 // threshold t = f+1, where <=f nodes can be malicious
}