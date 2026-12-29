import json, os, re, sys
root = sys.argv[1]

def rust_vals():
    src = open(os.path.join(root, "rust/src/lib.rs")).read()
    ax = re.search(r'AXIOM_ID: &str = "([^"]*)"', src).group(1)
    st = re.search(r'STATEMENT: &str = "((?:\\.|[^"])*)"', src).group(1)
    return {"AXIOM_ID": ax, "STATEMENT": st}

def py_vals():
    sys.path.insert(0, os.path.join(root, "python"))
    import axiom_assoc_pb as m
    return {"AXIOM_ID": m.AXIOM_ID, "STATEMENT": m.STATEMENT}

def c_vals():
    h = open(os.path.join(root, "c/include/axiom_assoc.h")).read()
    return {"AXIOM_ID": re.search(r'#define AXIOM_ID "([^"]*)"', h).group(1),
            "STATEMENT": re.search(r'#define STATEMENT "([^"]*)"', h).group(1)}

def go_vals():
    g = open(os.path.join(root, "go/axiom_assoc.go")).read()
    return {"AXIOM_ID": re.search(r'AxiomID = "([^"]*)"', g).group(1),
            "STATEMENT": re.search(r'Statement = "([^"]*)"', g).group(1)}

def js_vals():
    src = open(os.path.join(root, "js/index.js")).read()
    ax = re.search(r'AXIOM_ID = "([^"]*)"', src).group(1)
    st = re.search(r'STATEMENT = "((?:\\.|[^"])*)"', src).group(1)
    return {"AXIOM_ID": ax, "STATEMENT": st}

def json_vals():
    j = json.load(open(os.path.join(root, "data/axiom_assoc.json")))
    return {"AXIOM_ID": j["axiom_id"], "STATEMENT": j["statement"]}

ref = rust_vals()
for lang, fn in (("python", py_vals), ("c", c_vals), ("go", go_vals), ("js", js_vals), ("json", json_vals)):
    got = fn()
    assert got == ref, f"M45 mismatch on {lang}: {got} != {ref}"
print("M45: cross-language equality OK on AXIOM_ID/STATEMENT (rust/python/c/go/js/json)")
