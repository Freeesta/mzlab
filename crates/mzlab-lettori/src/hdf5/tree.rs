//! Groups (symbol table with a B-tree v1 and a local heap, or link messages) and the B-tree v1 that indexes the chunks of a dataset.
use super::object::{self, Msg};
use super::{bad, Cur, File};
use mzlab_core::error::Result;

/// One chunk of a chunked dataset: where it starts (in elements), its stored size, the filters it skipped and its address.
pub(crate) struct ChunkRef {
    pub start: u64,
    pub size: u32,
    pub mask: u32,
    pub addr: u64,
}

impl File {
    /// The object header address of the dataset or group at `path` ("a/b"), or `None` when a name is missing.
    pub(crate) fn lookup(&mut self, path: &str) -> Result<Option<u64>> {
        let mut at = self.root;
        for name in path.split('/').filter(|n| !n.is_empty()) {
            let msgs = self.messages(at)?;
            match self.child(&msgs, name)? {
                Some(a) => at = a,
                None => return Ok(None),
            }
        }
        Ok(Some(at))
    }

    fn child(&mut self, msgs: &[Msg], name: &str) -> Result<Option<u64>> {
        for m in msgs.iter().filter(|m| m.kind == object::LINK) {
            if let Some((n, addr)) = self.link(&m.data)? {
                if n == name {
                    return Ok(Some(addr));
                }
            }
        }
        if let Some(m) = msgs.iter().find(|m| m.kind == object::SYMBOL_TABLE) {
            let mut c = Cur::new(&m.data);
            let (tree, heap) = (c.uint(self.osz)?, c.uint(self.osz)?);
            return self.symbol_lookup(tree, heap, name);
        }
        // a group with dense link storage (fractal heap) keeps its links where this reader does not go
        if let Some(m) = msgs.iter().find(|m| m.kind == object::LINK_INFO) {
            let mut c = Cur::new(&m.data);
            c.skip(1)?;
            let flags = c.u8()?;
            if flags & 1 != 0 {
                c.skip(8)?;
            }
            if c.uint(self.osz)? != self.undefined() {
                return Err(bad("group with dense link storage"));
            }
        }
        Ok(None)
    }

    /// A hard link message: its name and the header address it points to (soft and external links give `None`).
    fn link(&self, m: &[u8]) -> Result<Option<(String, u64)>> {
        let mut c = Cur::new(m);
        c.skip(1)?;
        let flags = c.u8()?;
        let kind = if flags & 8 != 0 { c.u8()? } else { 0 };
        if flags & 4 != 0 {
            c.skip(8)?;
        }
        if flags & 16 != 0 {
            c.skip(1)?;
        }
        let n = c.uint(1 << (flags & 3))? as usize;
        let name = String::from_utf8_lossy(c.take(n)?).into_owned();
        Ok((kind == 0)
            .then(|| c.uint(self.osz))
            .transpose()?
            .map(|a| (name, a)))
    }

    fn symbol_lookup(&mut self, tree: u64, heap: u64, name: &str) -> Result<Option<u64>> {
        let h = self.read(heap, (8 + 2 * self.lsz + self.osz) as u64)?;
        if h.get(..4) != Some(b"HEAP") {
            return Err(bad("local heap signature"));
        }
        let mut c = Cur::new(&h);
        c.skip(8)?;
        let size = c.uint(self.lsz)?;
        c.skip(self.lsz)?;
        let data_at = c.uint(self.osz)?;
        let names = self.read(data_at, size)?;
        let mut stack = vec![(tree, 0usize)];
        while let Some((node, depth)) = stack.pop() {
            self.limits.profondita_ok(depth)?;
            let head = self.read(node, (8 + 2 * self.osz) as u64)?;
            if head.get(..4) != Some(b"TREE") || head.get(4) != Some(&0) {
                return Err(bad("group B-tree node"));
            }
            let (level, used) = (head[5], u16::from_le_bytes([head[6], head[7]]) as usize);
            let body = self.read(
                node + head.len() as u64,
                (used * (self.lsz + self.osz) + self.lsz) as u64,
            )?;
            let mut b = Cur::new(&body);
            for _ in 0..used {
                b.skip(self.lsz)?;
                let child = b.uint(self.osz)?;
                if level > 0 {
                    stack.push((child, depth + 1));
                } else if let Some(a) = self.symbol_node(child, &names, name)? {
                    return Ok(Some(a));
                }
            }
        }
        Ok(None)
    }

    fn symbol_node(&mut self, node: u64, names: &[u8], name: &str) -> Result<Option<u64>> {
        let head = self.read(node, 8)?;
        if head.get(..4) != Some(b"SNOD") {
            return Err(bad("symbol node signature"));
        }
        let n = u16::from_le_bytes([head[6], head[7]]) as usize;
        let entry = 2 * self.osz + 24;
        let body = self.read(node + 8, (n * entry) as u64)?;
        let mut c = Cur::new(&body);
        for _ in 0..n {
            let off = c.uint(self.osz)? as usize;
            let addr = c.uint(self.osz)?;
            c.skip(24)?;
            let tail = names
                .get(off..)
                .ok_or_else(|| bad("name outside the heap"))?;
            let end = tail.iter().position(|&x| x == 0).unwrap_or(tail.len());
            if tail[..end] == *name.as_bytes() {
                return Ok(Some(addr));
            }
        }
        Ok(None)
    }

    /// Every chunk of a one-dimensional chunked dataset, ordered by its first element.
    pub(crate) fn chunks(&mut self, tree: u64, rank: usize) -> Result<Vec<ChunkRef>> {
        let mut out = Vec::new();
        if tree == self.undefined() {
            return Ok(out);
        }
        let key = 8 + 8 * (rank + 1);
        let mut stack = vec![(tree, 0usize)];
        while let Some((node, depth)) = stack.pop() {
            self.limits.profondita_ok(depth)?;
            let head = self.read(node, (8 + 2 * self.osz) as u64)?;
            if head.get(..4) != Some(b"TREE") || head.get(4) != Some(&1) {
                return Err(bad("chunk B-tree node"));
            }
            let (level, used) = (head[5], u16::from_le_bytes([head[6], head[7]]) as usize);
            let body = self.read(
                node + head.len() as u64,
                (used * (key + self.osz) + key) as u64,
            )?;
            let mut b = Cur::new(&body);
            for _ in 0..used {
                let (size, mask) = (b.u32()?, b.u32()?);
                let start = b.uint(8)?;
                b.skip(8 * rank)?; // the offset in the element-size dimension
                let child = b.uint(self.osz)?;
                if level > 0 {
                    stack.push((child, depth + 1));
                } else {
                    out.push(ChunkRef {
                        start,
                        size,
                        mask,
                        addr: child,
                    });
                    self.limits.ok_entries(out.len() as u64)?;
                }
            }
        }
        out.sort_by_key(|c| c.start);
        Ok(out)
    }
}
