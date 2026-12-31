#!/usr/bin/env bash
# Fetches the community sigrok protocol decoders that judge the programs
# sigrok itself has no decoder for, each at a pinned commit, into
# $OUT (default software/target/outside-decoders). The tests load them with
# SIGROKDECODE_DIR=$OUT. They are other people's code, run as test
# tools only; none is copied into this repository.
set -euo pipefail
OUT=${OUT:-software/target/outside-decoders}
mkdir -p "$OUT"
# module  repository  commit  directory in the repository  files
while read -r module repo commit dir files; do
    [ -z "$module" ] || [ "${module:0:1}" = "#" ] && continue
    mkdir -p "$OUT/$module"
    for f in ${files//,/ }; do
        path=$f
        [ "$dir" = "." ] || path=$dir/$f
        url="https://raw.githubusercontent.com/$repo/$commit/$path"
        curl -fsSL --retry 3 "$url" -o "$OUT/$module/$f"
    done
    # A decoder's id must be its module's name, and unique.
    sed -i -E "0,/^(\s*)id = ['\"][^'\"]+['\"]/s//\1id = '$module'/" "$OUT/$module/pd.py"
    echo "$module: $repo@${commit:0:7}"
done <<'LIST'
dshot          hyp0dermik-code/sigrok-decoder-dshot   7145f2aa1db97c84d49417507a69e40c491ca574 .                          __init__.py,pd.py
joybus         loopj/sigrok-joybus-decoder            ab0549afd8f38e286a60b4311437d2c7334aab3c joybus                     __init__.py,pd.py
dcc            littleyoda/sigrok-DCC-Protocoll        7b2b00f1e3fa8e813033cbfdea34777a6da8a54b dcc                        __init__.py,pd.py
hdlc           BwanaFr/sigrok-hdlc-decoder            6a36c4016392c59c13d79f4c289aea23435257df .                          __init__.py,pd.py
arinc429       FrancescoTalotta/ARINC-429             9aee7981c4b84d5bd44facd49e69422464463b45 sigrok                     __init__.py,pd.py
mil1553        jmussman/libsigrokdecoder_mill-std-1553 5bd3da353b785b1720de1759fd63ba53e36dc199 mill-std-1533             __init__.py,pd.py
hx711          tuhde/Periph                           37a4a41a37e303a640021821ae94e6f06fcbb055 sigrok/hx711               __init__.py,pd.py
ppm            Matvik/pulseview_ppm_decoder           fa1f4d7a413bf7d6f420a2d414e1ee0241ccccc9 decoders/ppm               __init__.py,pd.py
dsl_spacewire  PXLogic/DSView                         3c6c26eb174e62df774cb1d90721199318c32884 libsigrokdecode4DSL/decoders/spacewire __init__.py,pd.py
dsl_sent       PXLogic/DSView                         3c6c26eb174e62df774cb1d90721199318c32884 libsigrokdecode4DSL/decoders/sent      __init__.py,pd.py
dsl_iso7816    PXLogic/DSView                         3c6c26eb174e62df774cb1d90721199318c32884 libsigrokdecode4DSL/decoders/iso7816   __init__.py,pd.py
dsl_qspi       PXLogic/DSView                         3c6c26eb174e62df774cb1d90721199318c32884 libsigrokdecode4DSL/decoders/qspi      __init__.py,pd.py
dsl_ps2        PXLogic/DSView                         3c6c26eb174e62df774cb1d90721199318c32884 libsigrokdecode4DSL/decoders/ps2       __init__.py,pd.py
pdm            ashley-b/sigrok-pd-pdm                 fcfcff5ecf1e030ac8e423a62674dfd6196abc9c pdm                        __init__.py,pd.py
LIST
# Two decoders give an annotation row the id of an annotation class, which
# this libsigrokdecode refuses to load: rename the row (display only).
sed -i "s/('parity', 'Parity Check'/('parity-row', 'Parity Check'/" "$OUT/arinc429/pd.py"
sed -i -E "s/\('ready', +'Ready', +\(ANN_READY/('ready-row', 'Ready', (ANN_READY/" "$OUT/hx711/pd.py"
# DSView annotations carry a colour code first, (colour, id, text): drop
# it for this libsigrokdecode (display only).
sed -i -E "s/^(\s*)\('[0-9]+', ('[^']*', '[^']*'\),\s*)$/\1(\2/" "$OUT/dsl_qspi/pd.py" "$OUT/dsl_ps2/pd.py"
# DSView gives `matched` as a bit mask, this libsigrokdecode as a tuple of
# booleans, one per condition of the last wait: the same test on the tuple
# (a bit past the last condition is 0 in the mask).
sed -i -E "s/\(self\.matched & \(0b1 << ([a-z_.0-9]+)\)\)/(len(self.matched) > \1 and self.matched[\1])/g" "$OUT/dsl_qspi/pd.py" "$OUT/dsl_ps2/pd.py"
# The QSPI decoder names its annotation rows after their classes: rename
# the rows.
sed -i -E "s/^(\s*)\('([^']*)', ('[^']*', ?\([0-9]+,\)\),)/\1('\2-row', \3/" "$OUT/dsl_qspi/pd.py"
# The PDM decoder names each annotation row after its class: rename the rows.
# It also predates the 'tags' attribute this libsigrokdecode requires.
sed -i "s/tuple((u,v,(i,))/tuple((u+'-row',v,(i,))/" "$OUT/pdm/pd.py"
sed -i "s/^    license = 'gplv2+'$/&\n    tags = ['Audio']/" "$OUT/pdm/pd.py"
# NumPy 2 no longer formats a one-element array as a number: take the
# element (the value is unchanged).
sed -i "s/self.out = scipy.signal.decimate(self.samples, self.decimate, self.filterOrder, 'fir')/self.out = float(scipy.signal.decimate(self.samples, self.decimate, self.filterOrder, 'fir')[0])/" "$OUT/pdm/pd.py"
