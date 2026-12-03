import hid, collections
devs = hid.enumerate()
by = collections.defaultdict(list)
for d in devs:
    by[(d.get('vendor_id'), d.get('product_id'))].append(d)
for k, v in sorted(by.items(), key=lambda kv: (kv[0][0] or 0, kv[0][1] or 0)):
    names = set((x.get('manufacturer_string') or '') + '|' + (x.get('product_string') or '') for x in v)
    print('%04X:%04X  n=%d  %s' % (k[0], k[1], len(v), '; '.join(sorted(names))[:90]))
