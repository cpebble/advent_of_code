import numpy as np

TEST = False
ckey: int = 5764801 if TEST else 12090988
dkey: int = 17807724 if TEST else 240583

R = 20201227

def transform(subj, loop) -> int:
    val = 1
    for i in range(loop):
        val = (val * subj) % R
    return val

def getLoopSize(pkey: int, subj=7) -> int:
    val = 1
    for i in range(1000000000):
        val = (val * subj) % R
        if val == pkey:
            return i+1
    raise Exception

print(cloop := getLoopSize(ckey))
print(dloop := getLoopSize(dkey))

(enc1 := transform(dkey, cloop))
(enc2 := transform(ckey, dloop))
assert enc1 == enc2
print(enc1)


