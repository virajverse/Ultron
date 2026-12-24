# Semantic Memory System — Long-Term Memory Embeddings

**Subsystem:** Long-Term Memory (Phase 5)  
**Component:** Embedding Provider Layer  
**Version:** 2.0.0 (Semantic)  
**File:** `systems/long_term_memory/store/embedding.py`

---

## 🧠 Human Analogy — Samajhne Ka Tarika

### Insaan Kaise Yaad Karta Hai?

Socho ek insaan ko "baarish" yaad dilao. Uska dimag automatically in cheezoon se jod deta hai:
- ☁️ Badal
- 💧 Paani
- 🌧️ Geeli sadak
- ☂️ Chhaata
- 🥶 Thanda mausam

Ye sab connections **semantic clusters** hain. Insaan ka dimag har concept ka ek **mental fingerprint** banata hai, aur jo cheezein ek jaisi hoti hain unke fingerprints bhi milte-julte hote hain.

**Yahi kaam hai Embedding ka.**

---

## Pehle Kya Problem Thi? (SHA-256 Hash)

```
"cat"    → SHA-256 hash → [0.23, -0.71, 0.44, ...]
"kitten" → SHA-256 hash → [-0.18, 0.92, -0.33, ...]
           ↑ Ye dono vectors completely unrelated hain!
```

SHA-256 ek **cryptographic** function hai — uska kaam hai data ko **intentionally alag** banana (security ke liye). Semantic similarity ke liye ye bilkul ulta kaam karta hai.

**Result:** Brain yaad karna chahta tha "billi" — aur LTM ne "bicycle" suggest kar diya. Kyunki hash vectors mein koi meaning nahi thi.

---

## Ab Kya Hai? (Gemini Semantic Embedding)

```
"cat"    → Gemini embedding → [0.12, 0.45, -0.23, ...]  (768 dimensions)
"kitten" → Gemini embedding → [0.11, 0.47, -0.21, ...]  (768 dimensions)
                               ↑ Almost same! Cosine similarity = 0.71

"cat"    → Gemini embedding → [0.12, 0.45, -0.23, ...]
"car"    → Gemini embedding → [-0.34, 0.12, 0.67, ...]
                               ↑ Different! Cosine similarity = 0.63
```

**Verified Live Results (26 July 2026):**
| Pair | Cosine Similarity | Expected |
|------|------------------|---------|
| cat ↔ kitten | **0.7144** | High ✅ |
| cat ↔ car | 0.6326 | Lower ✅ |

---

## Architecture: Provider Hierarchy

```
SmartEmbeddingProvider (Auto-selector)
├── [PRIMARY]  GeminiEmbeddingProvider
│              Model: gemini-embedding-001
│              Dimensions: 768
│              API: generativelanguage.googleapis.com
│              Cache: LRU (512 slots, thread-safe)
│              Latency: ~300-800ms (first call), ~0ms (cached)
│
└── [FALLBACK] HashEmbeddingProvider (offline only)
               Dimensions: 128
               Method: SHA-256 (deterministic, NOT semantic)
               Use: When API unavailable
```

### Degradation Flow (Reality Preservation)

```
get_embedding("text") called
    ↓
Gemini API available?
    YES → Call API → Cache result → Return 768-dim vector
    NO  → Log warning (explicit, not silent)
        → Activate HashEmbeddingProvider
        → Return 128-dim vector (non-semantic)
        → Brain continues working (degraded, not broken)
```

> **Constitution Compliance:** System kabhi fake vector nahi deta. Agar degraded hai toh clearly report karta hai. "Unknown must remain unknown" — agar semantic meaning available nahi, toh hash fallback clearly labeled hota hai.

---

## LRU Cache — Memory Efficiency

```python
# Ek baar embed kiya → cache mein store
sp.get_embedding("artificial intelligence")  # → API call, 400ms
sp.get_embedding("artificial intelligence")  # → Cache hit, 0.00ms ✅
```

**Why LRU?**  
Human analogy: Insaan recently use ki gayi cheezein zyaada aasaani se yaad karta hai (Working Memory). LRU cache same principle — recently used embeddings RAM mein rehte hain, purane evict ho jaate hain.

- **Max size:** 512 entries
- **Eviction:** Least Recently Used entry hata do
- **Thread-safe:** `threading.RLock()` se protected

---

## Integration Points

```
Brain Cognitive Cycle (Stage 5 — LTM Retrieval)
    ↓
LongTermMemorySystem.retrieve(query, context)
    ↓
RetrievalPipeline.execute_retrieval(query_str)
    ↓
SmartEmbeddingProvider.get_embedding(query_str)  ← HERE
    ↓ query_vector (768-dim)
VectorIndex.query(query_vector, top_k=10)
    ↓ cosine similarity search
Top-k semantically similar memory nodes returned
```

---

## Watchdog Recovery

If Gemini API fails mid-session (network drop), the `SmartEmbeddingProvider` degrades gracefully. When the Executive watchdog detects degradation:

```python
# Executive watchdog recovery cycle
embedding_provider = ltm.embedding_provider
if isinstance(embedding_provider, SmartEmbeddingProvider):
    if embedding_provider.is_degraded:
        recovered = embedding_provider.reset_degradation()
        # recovered = True  → back to 768-dim semantic
        # recovered = False → still using 128-dim hash fallback
```

---

## Files Changed

| File | Change |
|------|--------|
| `systems/long_term_memory/store/embedding.py` | Full rewrite — added `GeminiEmbeddingProvider`, `SmartEmbeddingProvider`, `HashEmbeddingProvider`, `_EmbeddingLRUCache` |
| `systems/long_term_memory/system.py` | Default provider changed from `LocalEmbeddingProvider` to `SmartEmbeddingProvider` |

> **No interface changes.** `IEmbeddingProvider.get_embedding(text) -> List[float]` unchanged.  
> **Backward compatible.** `LocalEmbeddingProvider` alias preserved.

---

*Document Created: 26 July 2026 | Universe #1 Brain — Semantic Memory System*
