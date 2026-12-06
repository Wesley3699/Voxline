use itertools::Itertools;
use sentencex::segment;

fn chunk_by_sentences(text: &str, sentences_per_chunk: usize) -> Vec<&str> {
    let base = text.as_ptr() as usize;
    segment("en", text)
        .into_iter()
        .map(str::trim)
        .filter(|s| !s.is_empty())
        .chunks(sentences_per_chunk)
        .into_iter()
        .map(|mut groups| {
            let first = groups.next().unwrap();
            let last = groups.last().unwrap_or(first);
            let start = first.as_ptr() as usize - base;
            let end = last.as_ptr() as usize - base + last.len();
            &text[start..end]
        })
        .collect()
}

#[tokio::main]
async fn main() {
    let text = "Dr. Smith went to Washington. He arrived at 5 p.m. What a trip! \
                The weather was great. He visited several museums. Then he took a train home. \
                It was a long ride.";

    let chunks = chunk_by_sentences(text, 4);

    for (i, chunk) in chunks.iter().enumerate() {
        println!("Chunk {}: {:?}", i, chunk);
    }
}
