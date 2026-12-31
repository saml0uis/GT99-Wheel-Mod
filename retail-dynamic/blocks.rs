// Per title: compact, seekable, independently compressed blocks.
// Each design has one face and (3D only) four colour/geometry pairs.
// The installer and game use the same file. Never cache a Car or TexSet.
type Block=[u32;3];
type Record=(Vec<u8>,Vec<Block>);
struct Writer{
    file:std::io::BufWriter<fs::File>,
    off:u32,
    seen:BTreeMap<[u8;32],Block>,
    rows:Vec<Record>,
}
impl Writer{
    fn new(path:&Path)->Self{
        let mut file=std::io::BufWriter::new(fs::File::create_new(path).unwrap());
        file.write_all(b"RIM3").unwrap();
        Self{file,off:4,seen:BTreeMap::new(),rows:vec![]}
    }
    fn block(&mut self,raw:&[u8])->Block{
        let key=sha256(raw);
        if let Some(id)=self.seen.get(&key){return *id}
        let mut e=flate2::write::ZlibEncoder::new(Vec::new(),flate2::Compression::fast());
        e.write_all(raw).unwrap();let data=e.finish().unwrap();
        let id=[self.off,data.len()as u32,raw.len()as u32];
        self.file.write_all(&data).unwrap();
        self.off=self.off.checked_add(id[1]).unwrap();
        self.seen.insert(key,id);id
    }
    fn record(&mut self,meta:Vec<u8>,raw:&[u8]){
        let mut blocks=vec![self.block(&raw[..9216])];
        let mut b=&raw[9216..];
        if !b.is_empty(){
            for _ in 0..4{
                let len=integer(b);let block=&b[4..4+len];b=&b[4+len..];
                assert!((12288+24*8..=12288+1023*8).contains(&len)&&(len-12288)%24==0);
                blocks.push(self.block(&block[..12288]));
                blocks.push(self.block(&block[12288..]));
            }
        }
        assert!(b.is_empty());self.rows.push((meta,blocks));
    }
    fn finish(mut self){
        let mut e=flate2::write::ZlibEncoder::new(Vec::new(),flate2::Compression::fast());
        serde_json::to_writer(&mut e,&self.rows).unwrap();
        self.file.write_all(&e.finish().unwrap()).unwrap();
        self.file.write_all(&self.off.to_le_bytes()).unwrap();
        self.file.flush().unwrap();self.file.get_ref().sync_all().unwrap();
        println!("{} unique blocks",self.seen.len())
    }
}
fn unpack(file:&Path,seq:&BTreeMap<&str,usize>,slots:&mut[Option<Rim>],title:usize){
    let bytes=fs::read(file).unwrap();assert_eq!(&bytes[..4],b"RIM3");
    let end=bytes.len()-4;let off=integer(&bytes[end..]);
    let index=flate2::read::ZlibDecoder::new(&bytes[off..end]);
    let rows:Vec<Record>=serde_json::from_reader(index.take(32<<20)).unwrap();
    let mut held=0;
    for (buf,blocks) in rows{
        let (t,kind,maker,name,id,key):(usize,String,String,String,String,String)=serde_json::from_slice(&buf).unwrap();
        assert_eq!(t,title);assert_eq!(blocks.len(),if t<3{1}else{9});
        for &[offset,len,size] in &blocks{
            assert!(offset>=4 && offset as usize+len as usize<=off && size<=12288);
        }
        let [p,n,size]=blocks[0];assert_eq!(size,9216);
        let mut face=vec![0;9216];
        flate2::read::ZlibDecoder::new(&bytes[p as usize..][..n as usize]).read_exact(&mut face).unwrap();
        let mesh=serde_json::to_vec(&blocks).unwrap();
