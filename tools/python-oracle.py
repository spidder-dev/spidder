#!/usr/bin/env python3
"""Write the answers the runtime's Python helpers must give, from CPython.

Each case names a runtime helper, its arguments, and the Python expression
it stands for. CPython evaluates the expression; tests/python-semantics.mjs
then calls the helper and requires the same value, or the same exception.

    python3 tools/python-oracle.py          # rewrite the answers
    python3 tools/python-oracle.py --check  # fail if they are out of date
"""

import ast
import json
import math
import sys
import warnings
from pathlib import Path
from urllib.parse import quote, quote_plus, urlencode  # noqa: F401 - the cases call them

# Cases like `[1]['a']` are wrong on purpose; Python warns while compiling them.
warnings.filterwarnings("ignore", category=SyntaxWarning)

ROOT = Path(__file__).resolve().parent.parent
OUT = ROOT / "tests" / "fixtures" / "data" / "python-oracle.json"
PAGE = ROOT / "tests" / "fixtures" / "python.py"
# The buttons tests/browser/python.html clicks, in order.
CLICKS = ["more-n", "next", "add-tag", "next", "next", "rename"]

CASES = [
 ("pySub",[7,2],"7-2"),("pySub",[1.5,True],"1.5-True"),("pySub",["a",1],"'a'-1"),
 ("pyMul",["ab",3],"'ab'*3"),("pyMul",[3,"ab"],"3*'ab'"),("pyMul",["ab",-1],"'ab'*-1"),("pyMul",[[1,2],2],"[1,2]*2"),
 ("pyMul",["a",1.5],"'a'*1.5"),("pyMul",[2.5,4],"2.5*4"),("pyMul",[None,2],"None*2"),
 ("pyDiv",[7,2],"7/2"),("pyDiv",[1,0],"1/0"),("pyDiv",[-1,4],"-1/4"),
 ("pyFloordiv",[7,2],"7//2"),("pyFloordiv",[-7,2],"-7//2"),("pyFloordiv",[7,-2],"7//-2"),("pyFloordiv",[7.5,2],"7.5//2"),("pyFloordiv",[1,0],"1//0"),
 ("pyMod",[-7,3],"-7%3"),("pyMod",[7,-3],"7%-3"),("pyMod",[7.5,2],"7.5%2"),("pyMod",[-7.5,2],"-7.5%2"),("pyMod",[5,0],"5%0"),("pyMod",[6,3],"6%3"),
 ("pyPow",[2,10],"2**10"),("pyPow",[2,-1],"2**-1"),("pyPow",[0,-1],"0**-1"),("pyPow",[-8,2],"(-8)**2"),
 ("pyNeg",[3],"-3"),("pyNeg",[True],"-True"),("pyNeg",["a"],"-'a'"),("pyPos",[None],"+None"),
 ("pyRange",[5],"list(range(5))"),("pyRange",[2,8,3],"list(range(2,8,3))"),("pyRange",[5,0,-2],"list(range(5,0,-2))"),("pyRange",[1,5,0],"range(1,5,0)"),("pyRange",[1.5],"range(1.5)"),("pyRange",[3,1],"list(range(3,1))"),
 ("pyEnumerate",[["a","b"]],"[list(p) for p in enumerate(['a','b'])]"),("pyEnumerate",["xy",1],"[list(p) for p in enumerate('xy',1)]"),
 ("pyZip",[[1,2,3],"ab"],"[list(p) for p in zip([1,2,3],'ab')]"),
 ("pyMin",[[3,1,2]],"min([3,1,2])"),("pyMin",[3,1,2],"min(3,1,2)"),("pyMax",[["b","a","c"]],"max(['b','a','c'])"),("pyMin",[[]],"min([])"),
 ("pyMax",[[[1,2],[1,3],[0,9]]],"max([[1,2],[1,3],[0,9]])"),("pyMin",[[1,"a"]],"min([1,'a'])"),("pyMax",[[1,True,1.0]],"max([1,True,1.0])"),
 ("pySum",[[1,2,3.5]],"sum([1,2,3.5])"),("pySum",[[1,2],10],"sum([1,2],10)"),("pySum",[[[1],[2]],[]],"sum([[1],[2]],[])"),("pySum",[["a"],""],"sum(['a'],'')"),
 ("pyAbs",[-3.5],"abs(-3.5)"),("pyAbs",["x"],"abs('x')"),
 ("pyRound",[2.5],"round(2.5)"),("pyRound",[3.5],"round(3.5)"),("pyRound",[-2.5],"round(-2.5)"),("pyRound",[0.125,2],"round(0.125,2)"),("pyRound",[0.375,2],"round(0.375,2)"),
 ("pyRound",[2.675,2],"round(2.675,2)"),("pyRound",[1234.5,-2],"round(1234.5,-2)"),("pyRound",[1250,-2],"round(1250,-2)"),("pyRound",[1350,-2],"round(1350,-2)"),("pyRound",[-0.4],"round(-0.4)"),("pyRound",[1.23456,3],"round(1.23456,3)"),
 ("pyInt",["42"],"int('42')"),("pyInt",[" -7 "],"int(' -7 ')"),("pyInt",["1_000"],"int('1_000')"),("pyInt",["4.2"],"int('4.2')"),("pyInt",["abc"],"int('abc')"),("pyInt",[-3.9],"int(-3.9)"),("pyInt",[True],"int(True)"),("pyInt",[None],"int(None)"),("pyInt",[""],"int('')"),
 ("pyFloat",["3.5"],"float('3.5')"),("pyFloat",[" 1e3 "],"float(' 1e3 ')"),("pyFloat",[".5"],"float('.5')"),("pyFloat",["5."],"float('5.')"),("pyFloat",["-inf"],"float('-inf')"),("pyFloat",["x"],"float('x')"),("pyFloat",["1_0.5"],"float('1_0.5')"),
 ("pyAny",[[0,"",None]],"any([0,'',None])"),("pyAny",[[0,"a"]],"any([0,'a'])"),("pyAll",[[]],"all([])"),("pyAll",[[1,[]]],"all([1,[]])"),
 ("pyUpper",["héllo"],"'héllo'.upper()"),("pyLower",["ABC"],"'ABC'.lower()"),("pyUpper",[5],"(5).upper()"),
 ("pyStrip",["  hi \n"],"'  hi \\n'.strip()"),("pyStrip",["xxhixx","x"],"'xxhixx'.strip('x')"),("pyLstrip",["  a  "],"'  a  '.lstrip()"),("pyRstrip",["a.,","., "],"'a.,'.rstrip('., ')"),
 ("pyCapitalize",["hELLO world"],"'hELLO world'.capitalize()"),("pyTitle",["they're 1st bill"],"\"they're 1st bill\".title()"),
 ("pySplit",["  a  b c "],"'  a  b c '.split()"),("pySplit",["a,b,,c",","],"'a,b,,c'.split(',')"),("pySplit",["a,b,c",",",1],"'a,b,c'.split(',',1)"),("pySplit",[" a b c ",None,1],"' a b c '.split(None,1)"),("pySplit",["",","],"''.split(',')"),("pySplit",["",],"''.split()"),("pySplit",["a",""],"'a'.split('')"),
 ("pyJoin",[", ",["a","b"]],"', '.join(['a','b'])"),("pyJoin",["-","abc"],"'-'.join('abc')"),("pyJoin",[",",["a",1]],"','.join(['a',1])"),
 ("pyReplace",["aaa","a","b"],"'aaa'.replace('a','b')"),("pyReplace",["aaa","a","b",2],"'aaa'.replace('a','b',2)"),("pyReplace",["ab","","-"],"'ab'.replace('','-')"),("pyReplace",["ab","","-",2],"'ab'.replace('','-',2)"),("pyReplace",["aaa","a","b",0],"'aaa'.replace('a','b',0)"),
 ("pyStartswith",["hello","he"],"'hello'.startswith('he')"),("pyStartswith",["hello",["x","h"]],"'hello'.startswith(('x','h'))"),("pyEndswith",["hello","lo"],"'hello'.endswith('lo')"),
 ("pyFind",["hello","l"],"'hello'.find('l')"),("pyFind",["hello","z"],"'hello'.find('z')"),
 ("pyZfill",["42",5],"'42'.zfill(5)"),("pyZfill",["-42",5],"'-42'.zfill(5)"),("pyZfill",["abc",2],"'abc'.zfill(2)"),
 ("pyIsdigit",["123"],"'123'.isdigit()"),("pyIsdigit",[""],"''.isdigit()"),("pyIsdigit",["1a"],"'1a'.isdigit()"),
 ("pyGet",[{"a":1},"a"],"{'a':1}.get('a')"),("pyGet",[{"a":1},"b"],"{'a':1}.get('b')"),("pyGet",[{"a":1},"b",0],"{'a':1}.get('b',0)"),("pyGet",[[1],"a"],"[1].get('a')"),
 ("pyKeys",[{"a":1,"b":2}],"list({'a':1,'b':2}.keys())"),("pyValues",[{"a":1,"b":2}],"list({'a':1,'b':2}.values())"),("pyItems",[{"a":1}],"[list(p) for p in {'a':1}.items()]"),
 ("pyKey",[{"a":1},"a"],"{'a':1}['a']"),("pyKey",[{"a":None},"a"],"{'a':None}['a']"),("pyKey",[{"a":1},"b"],"{'a':1}['b']"),("pyKey",[{},"constructor"],"{}['constructor']"),
 ("pyKey",[{},"toString"],"{}['toString']"),("pyKey",[{"f":[1]},"f"],"{'f':[1]}['f']"),("pyKey",[[1],"a"],"[1]['a']"),("pyKey",["abc","length"],"'abc'['length']"),("pyKey",[5,"a"],"(5)['a']"),
 ("pyPosition",[[1,2,3],0],"[1,2,3][0]"),("pyPosition",[[1,2,3],-1],"[1,2,3][-1]"),("pyPosition",[[1,2,3],3],"[1,2,3][3]"),("pyPosition",[[1,2,3],-4],"[1,2,3][-4]"),
 ("pyPosition",["abc",5],"'abc'[5]"),("pyPosition",["abc",-1],"'abc'[-1]"),("pyPosition",[[None],0],"[None][0]"),("pyPosition",[[],0],"[][0]"),
 ("pyItem",[[1],5],"[1][5]"),("pyItem",[[1],-1],"[1][-1]"),("pyItem",[{"a":1},0],"{'a':1}[0]"),
 ("floatStr",[2.0],"str(2.0)"),("floatStr",[-0.0],"str(-0.0)"),("floatStr",[1.5],"str(1.5)"),("floatStr",[100.0],"str(100.0)"),("floatStr",[1e16],"str(1e16)"),("floatStr",[-1e16],"str(-1e16)"),
 ("floatStr",[1.2345678901234568e17],"str(1.2345678901234568e17)"),("floatStr",[9999999999999998.0],"str(9999999999999998.0)"),("floatStr",[1e-05],"str(1e-05)"),("floatStr",[1e300],"str(1e300)"),
 ("floatStr",["a"],"str('a')"),("floatStr",[None],"str(None)"),("floatStr",[True],"str(True)"),("floatStr",[[1.5]],"str([1.5])"),
 ("pyAt",[[1,2,3],-1],"[1,2,3][-1]"),("pyAt",[[1,2,3],3],"[1,2,3][3]"),("pyAt",["abc",1],"'abc'[1]"),("pyAt",[{"a":1},"b"],"{'a':1}['b']"),("pyAt",[[1],"a"],"[1]['a']"),("pyAt",[5,0],"(5)[0]"),
 ("pySlice",[[0,1,2,3,4],1,3,None],"[0,1,2,3,4][1:3]"),("pySlice",["hello",None,None,-1],"'hello'[::-1]"),("pySlice",[[0,1,2,3,4],-2,None,None],"[0,1,2,3,4][-2:]"),
 ("pySlice",[[0,1,2,3,4],None,None,2],"[0,1,2,3,4][::2]"),("pySlice",[[0,1,2,3,4],4,0,-2],"[0,1,2,3,4][4:0:-2]"),("pySlice",["abc",5,10,None],"'abc'[5:10]"),
 ("sorted",[[10,9,1.5]],"sorted([10,9,1.5])"),("sorted",[[3,1,2],None,True],"sorted([3,1,2],reverse=True)"),("sorted",["bca"],"sorted('bca')"),
 ("sorted",[[[1,"b"],[1,"a"],[0,"z"]]],"sorted([[1,'b'],[1,'a'],[0,'z']])"),("sorted",[[1,"a"]],"sorted([1,'a'])"),("sorted",[[True,0,0.5]],"sorted([True,0,0.5])"),
 ("pyQuote",["a b&c=d/e?f#g+h"],"quote('a b&c=d/e?f#g+h')"),("pyQuote",["a b/c",""],"quote('a b/c','')"),("pyQuote",["héllo ✓ 😀"],"quote('héllo ✓ 😀')"),
 ("pyQuote",["!'()*~._-"],"quote(\"!'()*~._-\")"),("pyQuote",["a:b@c",":@"],"quote('a:b@c',':@')"),("pyQuote",["x y","é/"],"quote('x y','é/')"),("pyQuote",[""],"quote('')"),
 ("pyQuote",[5],"quote(5)"),("pyQuote",[None],"quote(None)"),("pyQuote",["abc",5],"quote('abc',5)"),("pyQuote",["",5],"quote('',5)"),
 ("pyQuotePlus",["a b&c+d"],"quote_plus('a b&c+d')"),("pyQuotePlus",["a/b"],"quote_plus('a/b')"),("pyQuotePlus",["a b/c","/"],"quote_plus('a b/c','/')"),("pyQuotePlus",[5],"quote_plus(5)"),("pyQuotePlus",["a b",5],"quote_plus('a b',5)"),
 ("pyUrlencode",[{"q":"a b&c","page":2}],"urlencode({'q':'a b&c','page':2})"),("pyUrlencode",[{"q":"a/b"},False,"/"],"urlencode({'q':'a/b'},False,'/')"),
 ("pyUrlencode",[{"t":["a","b"]}],"urlencode({'t':['a','b']})"),("pyUrlencode",[{"t":["a","b"]},True],"urlencode({'t':['a','b']},True)"),
 ("pyUrlencode",[{"t":"ab","n":None,"b":True,"x":1.5,"d":{"k":1},"e":[]},True],"urlencode({'t':'ab','n':None,'b':True,'x':1.5,'d':{'k':1},'e':[]},True)"),
 ("pyUrlencode",[[["a",1],["a",2]]],"urlencode([('a',1),('a',2)])"),("pyUrlencode",[[]],"urlencode([])"),("pyUrlencode",[{"é":"ü/"}],"urlencode({'é':'ü/'})"),
 ("pyUrlencode",["ab"],"urlencode('ab')"),("pyUrlencode",[5],"urlencode(5)"),("pyUrlencode",[None],"urlencode(None)"),
 ("pyUrlencode",[[["a",1,2]]],"urlencode([('a',1,2)])"),("pyUrlencode",[[["a",1],"bc"]],"urlencode([('a',1),'bc'])"),("pyUrlencode",[[["a",1],"b"]],"urlencode([('a',1),'b'])"),
 # str methods: positions
 ("pyFind",["hello","l",3],"'hello'.find('l',3)"),("pyFind",["hello","l",-2],"'hello'.find('l',-2)"),("pyFind",["hello","l",0,2],"'hello'.find('l',0,2)"),
 ("pyFind",["abc","",3],"'abc'.find('',3)"),("pyFind",["abc","",4],"'abc'.find('',4)"),("pyFind",["abc","",2,1],"'abc'.find('',2,1)"),("pyFind",["abc",1],"'abc'.find(1)"),
 ("pyFind",["hello","l",None,4],"'hello'.find('l',None,4)"),
 ("pyRfind",["hello","l"],"'hello'.rfind('l')"),("pyRfind",["hello","l",0,3],"'hello'.rfind('l',0,3)"),("pyRfind",["hello","z"],"'hello'.rfind('z')"),("pyRfind",["abc",""],"'abc'.rfind('')"),
 ("pyIndex",["hello","l"],"'hello'.index('l')"),("pyIndex",["hello","z"],"'hello'.index('z')"),("pyIndex",["hello","l",4],"'hello'.index('l',4)"),
 ("pyIndex",[[1,2,3,2],2],"[1,2,3,2].index(2)"),("pyIndex",[[1,2,3,2],2,2],"[1,2,3,2].index(2,2)"),("pyIndex",[[1,2],5],"[1,2].index(5)"),("pyIndex",[[1,2,3],3,-1],"[1,2,3].index(3,-1)"),
 ("pyRindex",["hello","l"],"'hello'.rindex('l')"),("pyRindex",["hello","z"],"'hello'.rindex('z')"),
 ("pyCount",["banana","an"],"'banana'.count('an')"),("pyCount",["aaaa","aa"],"'aaaa'.count('aa')"),("pyCount",["abc",""],"'abc'.count('')"),("pyCount",["banana","a",2],"'banana'.count('a',2)"),
 ("pyCount",["abc","",5],"'abc'.count('',5)"),("pyCount",[[1,2,1,"1"],1],"[1,2,1,'1'].count(1)"),
 # str methods: pieces
 ("pyPartition",["a=b=c","="],"'a=b=c'.partition('=')"),("pyPartition",["abc","="],"'abc'.partition('=')"),("pyPartition",["abc",""],"'abc'.partition('')"),("pyPartition",["abc",1],"'abc'.partition(1)"),
 ("pyRpartition",["a=b=c","="],"'a=b=c'.rpartition('=')"),("pyRpartition",["abc","="],"'abc'.rpartition('=')"),
 ("pyRsplit",["a,b,c",",",1],"'a,b,c'.rsplit(',',1)"),("pyRsplit",["  a  b c ",None,1],"'  a  b c '.rsplit(None,1)"),("pyRsplit",[" a b "],"' a b '.rsplit()"),("pyRsplit",["  a b ",None,0],"'  a b '.rsplit(None,0)"),("pyRsplit",["a b c",None,5],"'a b c'.rsplit(None,5)"),("pyRsplit",["a,b",""],"'a,b'.rsplit('')"),("pyRsplit",["a,,b",","],"'a,,b'.rsplit(',')"),
 ("pySplitlines",["a\nb\r\nc\rd"],"'a\\nb\\r\\nc\\rd'.splitlines()"),("pySplitlines",["a\nb\n",True],"'a\\nb\\n'.splitlines(True)"),("pySplitlines",[""],"''.splitlines()"),("pySplitlines",["a\u2028b\x0cc"],"'a\\u2028b\\x0cc'.splitlines()"),
 ("pyRemoveprefix",["unhappy","un"],"'unhappy'.removeprefix('un')"),("pyRemoveprefix",["happy","un"],"'happy'.removeprefix('un')"),("pyRemovesuffix",["file.py",".py"],"'file.py'.removesuffix('.py')"),("pyRemovesuffix",["a",""],"'a'.removesuffix('')"),
 # str methods: tests and case
 ("pyIsalpha",["abcé"],"'abcé'.isalpha()"),("pyIsalpha",["ab1"],"'ab1'.isalpha()"),("pyIsalpha",[""],"''.isalpha()"),("pyIsalnum",["ab12"],"'ab12'.isalnum()"),("pyIsalnum",["ab 1"],"'ab 1'.isalnum()"),
 ("pyIsdecimal",["123"],"'123'.isdecimal()"),("pyIsdecimal",["½"],"'½'.isdecimal()"),("pyIsnumeric",["½3"],"'½3'.isnumeric()"),("pyIsnumeric",["3a"],"'3a'.isnumeric()"),
 ("pyIsspace",[" \t\n"],"' \\t\\n'.isspace()"),("pyIsspace",[""],"''.isspace()"),("pyIsspace",[" a"],"' a'.isspace()"),
 ("pyIsupper",["ABC1"],"'ABC1'.isupper()"),("pyIsupper",["123"],"'123'.isupper()"),("pyIsupper",["AbC"],"'AbC'.isupper()"),("pyIslower",["abc!"],"'abc!'.islower()"),("pyIslower",[""],"''.islower()"),
 ("pyIstitle",["Hello World"],"'Hello World'.istitle()"),("pyIstitle",["Hello world"],"'Hello world'.istitle()"),("pyIstitle",["They'Re"],"\"They'Re\".istitle()"),("pyIstitle",["123"],"'123'.istitle()"),
 ("pySwapcase",["Hello World 1"],"'Hello World 1'.swapcase()"),("pyCasefold",["Straße"],"'Straße'.casefold()"),("pyCasefold",["ABC"],"'ABC'.casefold()"),
 # str methods: widths
 ("pyCenter",["ab",7],"'ab'.center(7)"),("pyCenter",["abc",6],"'abc'.center(6)"),("pyCenter",["ab",6,"*"],"'ab'.center(6,'*')"),("pyCenter",["abc",2],"'abc'.center(2)"),
 ("pyCenter",["a",4],"'a'.center(4)"),("pyCenter",["a",5,"**"],"'a'.center(5,'**')"),("pyCenter",["a",5,1],"'a'.center(5,1)"),
 ("pyLjust",["ab",5,"."],"'ab'.ljust(5,'.')"),("pyRjust",["ab",5],"'ab'.rjust(5)"),("pyRjust",["😀",3],"'😀'.rjust(3)"),
 # str.format()
 ("pyStrFormat",["{} and {}",["a",1],{}],"'{} and {}'.format('a',1)"),("pyStrFormat",["{1}{0}{1}",["a","b"],{}],"'{1}{0}{1}'.format('a','b')"),
 ("pyStrFormat",["{name}!",[],{"name":"Ann"}],"'{name}!'.format(name='Ann')"),("pyStrFormat",["{:.2f}|{:>5}",[3.14159,"x"],{}],"'{:.2f}|{:>5}'.format(3.14159,'x')"),
 ("pyStrFormat",["{0[a]} {0[b]}",[{"a":1,"b":2}],{}],"'{0[a]} {0[b]}'.format({'a':1,'b':2})"),("pyStrFormat",["{!r}",["hi"],{}],"'{!r}'.format('hi')"),
 ("pyStrFormat",["{{}} {}",[1],{}],"'{{}} {}'.format(1)"),("pyStrFormat",["{} {0}",[1],{}],"'{} {0}'.format(1)"),("pyStrFormat",["{0} {}",[1],{}],"'{0} {}'.format(1)"),
 ("pyStrFormat",["{} {}",[1],{}],"'{} {}'.format(1)"),("pyStrFormat",["{x}",[],{}],"'{x}'.format()"),("pyStrFormat",["{:{}}",["a",4],{}],"'{:{}}'.format('a',4)"),
 ("pyStrFormat",["{0[1]}",[[5,6]],{}],"'{0[1]}'.format([5,6])"),("pyStrFormat",["{",[],{}],"'{'.format()"),("pyStrFormat",["}",[],{}],"'}'.format()"),("pyStrFormat",["{:,}",[1234567],{}],"'{:,}'.format(1234567)"),
 # list and dict changes that give a value
 ("pyCopy",[[1,[2]]],"[1,[2]].copy()"),("pyCopy",[{"a":1}],"{'a':1}.copy()"),
 ("pyDictPop",[{"a":1},"a"],"{'a':1}.pop('a')"),("pyDictPop",[{"a":1},"b"],"{'a':1}.pop('b')"),("pyDictPop",[{"a":1},"b",0],"{'a':1}.pop('b',0)"),("pyDictPop",[{"a":1},"b",None],"{'a':1}.pop('b',None)"),
 ("pySetdefault",[{"a":1},"a",5],"{'a':1}.setdefault('a',5)"),("pySetdefault",[{"a":1},"b",5],"{'a':1}.setdefault('b',5)"),("pySetdefault",[{"a":1},"b"],"{'a':1}.setdefault('b')"),
 ("pyPopitem",[{"a":1,"b":2}],"{'a':1,'b':2}.popitem()"),("pyPopitem",[{}],"{}.popitem()"),
 # builtins
 ("pyMinBy",[[[3,1,2]],None,False,None],"min([3,1,2])"),("pyMinBy",[[[]],None,True,0],"min([],default=0)"),("pyMaxBy",[[[]],None,True,None],"max([],default=None)"),
 ("pyMaxBy",[[[]],None,False,None],"max([])"),("pyMaxBy",[[1,2],None,True,0],"max(1,2,default=0)"),("pyMaxBy",[[[2,5]],None,True,0],"max([2,5],default=0)"),
 ("pyDivmod",[7,2],"divmod(7,2)"),("pyDivmod",[-7,2],"divmod(-7,2)"),("pyDivmod",[7,-2],"divmod(7,-2)"),("pyDivmod",[7.5,2],"divmod(7.5,2)"),("pyDivmod",[1,0],"divmod(1,0)"),("pyDivmod",["a",1],"divmod('a',1)"),
 ("pyChr",[65],"chr(65)"),("pyChr",[128512],"chr(128512)"),("pyChr",[-1],"chr(-1)"),("pyChr",[1114112],"chr(1114112)"),("pyChr",["a"],"chr('a')"),
 ("pyOrd",["a"],"ord('a')"),("pyOrd",["😀"],"ord('😀')"),("pyOrd",["ab"],"ord('ab')"),("pyOrd",[""],"ord('')"),("pyOrd",[5],"ord(5)"),
 ("pyHex",[255],"hex(255)"),("pyHex",[-255],"hex(-255)"),("pyHex",[0],"hex(0)"),("pyHex",[1.5],"hex(1.5)"),("pyHex",[True],"hex(True)"),
 ("pyOct",[8],"oct(8)"),("pyOct",[-8],"oct(-8)"),("pyBin",[5],"bin(5)"),("pyBin",[-5],"bin(-5)"),("pyBin",[0],"bin(0)"),("pyBin",["5"],"bin('5')"),
 ("pyPowMod",[2,10],"pow(2,10)"),("pyPowMod",[2,10,1000],"pow(2,10,1000)"),("pyPowMod",[3,-1,7],"pow(3,-1,7)"),("pyPowMod",[2,-1,4],"pow(2,-1,4)"),("pyPowMod",[2,3,0],"pow(2,3,0)"),
 ("pyPowMod",[-2,3,5],"pow(-2,3,5)"),("pyPowMod",[2,3,-5],"pow(2,3,-5)"),("pyPowMod",[3,-1,-7],"pow(3,-1,-7)"),("pyPowMod",[10,1,-5],"pow(10,1,-5)"),("pyPowMod",[2,-1],"pow(2,-1)"),("pyPowMod",[123456789,987654321,1000000007],"pow(123456789,987654321,1000000007)"),
 ("pyRepr",["it's"],"repr(\"it's\")"),("pyRepr",["a\nb"],"repr('a\\nb')"),("pyRepr",[[1,"a",None,True]],"repr([1,'a',None,True])"),("pyRepr",[{"a":[1.5]}],"repr({'a':[1.5]})"),("pyRepr",[1e22],"repr(1e22)"),
 ("pyFormatBuiltin",[3.14159,".2f"],"format(3.14159,'.2f')"),("pyFormatBuiltin",[42],"format(42)"),("pyFormatBuiltin",[1234567,","],"format(1234567,',')"),("pyFormatBuiltin",["ab","^6"],"format('ab','^6')"),("pyFormatBuiltin",[1,5],"format(1,5)"),
 ("pyDict",[[["a",1],["b",2]],{}],"dict([('a',1),('b',2)])"),("pyDict",[{"a":1},{"b":2}],"dict({'a':1},b=2)"),("pyDict",[[["a",1,2]],{}],"dict([('a',1,2)])"),
 ("pyDict",[[["a",1],["a",2]],{}],"dict([('a',1),('a',2)])"),("pyDict",[5,{}],"dict(5)"),
 ("pySlice",["abc",-10,2,None],"'abc'[-10:2]"),("pySlice",["abc",None,None,0],"'abc'[::0]"),("pySlice",[[0,1,2],3,1,None],"[0,1,2][3:1]"),("pySlice",[[0,1,2,3],-1,-10,-1],"[0,1,2,3][-1:-10:-1]"),
]
FORMATS = [  # (value, spec, repr)
 (3.14159,".2f",False),(0.125,".2f",False),(0.375,".2f",False),(2.5,".0f",False),(1234567.891,",.2f",False),(1234567,",",False),(42,"05d",False),(-42,"05d",False),
 (42,">6",False),("hi","<6",False),("hi","^7",False),("hi","*^7",False),(7,"+d",False),(7," d",False),(0.256,".1%",False),(12345.678,".3e",False),(0.000123,"e",False),
 (3.14159,".3",False),(1234.5,".2",False),(0.0001234,".3",False),("abcdef",".3",False),("abc",".3s",False),(3.5,"d",False),("x","d",False),
 (True,"",False),(True,">5",False),(None,"",False),(None,">5",False),("it's","",True),([1,"a"],"",True),(-0.0,".1f",False),(1e22,".1f",False),(-1234.5,",.1f",False),
 (5,"=+6",False),(1.5,"x<8.2f",False),(1000000,",d",False),(2.5,"",False),(255,"",True),
]
# Formatted as the compiler formats a value it takes for a float: a whole one
# keeps its `.0`, and one that turns out not to be a number (`td / 2` is a
# timedelta) is formatted as it is. (value, spec, repr)
FLOAT_FORMATS = [
 (2.0,"",False),(2.0,">6",False),(1234.0,",",False),(-0.0,">5",False),(3.0,"^9",False),(2.0,"+",False),(1e16,">8",False),
 (2.0,"d",False),(2.0,".2f",False),(2.5,",",False),(2.0,"*<6",False),
 (2.0,"",True),(2.0,">6",True),("a","",True),("a","",False),(None,"",True),([1.5],"",True),("it's",">8",True),
]


def outcome(compute):
    try:
        value = compute()
    except Exception as error:  # noqa: BLE001 - the exception is the answer
        return {"error": type(error).__name__}
    # JSON has no infinities: spell them, as the test does.
    if isinstance(value, float) and not math.isfinite(value):
        value = str(value)
    return {"ok": value}


def page_answers():
    """Run tests/fixtures/python.py's component in CPython.

    Every `p(...)` and `ul(...)` with a `className` is evaluated as plain
    Python with the component's state, and so is every button's lambda.
    Of a `p` with an `id`, it is the `className` that is evaluated.
    The result is what each line must read, at the start and after each
    click in CLICKS.
    """
    tree = ast.parse(PAGE.read_text())
    # The file's own constants and helpers, and those it imports from its
    # folder, run as ordinary Python.
    module = {}
    for statement in tree.body:
        if isinstance(statement, ast.ImportFrom) and statement.module != "spidder":
            other = PAGE.parent / (statement.module.replace(".", "/") + ".py")
            imported = {}
            exec(other.read_text(), imported)
            for alias in statement.names:
                module[alias.asname or alias.name] = imported[alias.name]
        elif isinstance(statement, (ast.Assign, ast.AnnAssign)) or (
            isinstance(statement, ast.FunctionDef) and not statement.decorator_list
        ):
            exec(ast.unparse(statement), module)
    component = next(node for node in tree.body if isinstance(node, ast.FunctionDef) and node.decorator_list)
    values, lines, buttons = {}, {}, {}
    for statement in component.body:
        if isinstance(statement, ast.Assign) and isinstance(statement.targets[0], ast.Tuple):
            value_name, setter = (target.id for target in statement.targets[0].elts)
            values[value_name] = eval(ast.unparse(statement.value.args[0]))
            buttons.setdefault("setters", {})[setter] = value_name
    for call in ast.walk(component):
        if not isinstance(call, ast.Call) or not isinstance(call.func, ast.Name):
            continue
        keywords = {k.arg: k.value for k in call.keywords}
        if "className" not in keywords:
            continue
        if "id" in keywords:
            lines["#" + keywords["id"].value] = ("class", ast.unparse(keywords["className"]))
            continue
        label = keywords["className"].value
        if call.func.id in ("p", "ul"):
            lines[label] = (call.func.id, ast.unparse(call.args[0]))
        elif call.func.id == "button":
            buttons[label] = ast.unparse(keywords["on_click"].body)
    setters = buttons.pop("setters")

    def li(text, key=None):
        return text

    def read():
        scope = dict(module, **values, li=li)
        out = {}
        for label, (kind, source) in lines.items():
            result = eval(source, scope)
            out[label] = list(result) if kind == "ul" else str(result)
        return out

    steps = [{"click": None, "expect": read()}]
    for click in CLICKS:
        scope = dict(module, **values)
        for setter, value_name in setters.items():
            scope[setter] = lambda new, name=value_name: values.__setitem__(name, new)
        eval(buttons[click], scope)
        steps.append({"click": click, "expect": read()})
    return steps


def answers():
    return {
        "python": sys.version.split()[0],
        "cases": [
            {"call": function, "args": args, "python": expression, **outcome(lambda: eval(expression))}
            for function, args, expression in CASES
        ],
        "page": page_answers(),
        "formats": [
            {"value": value, "spec": spec, "repr": use_repr,
             **outcome(lambda: format(repr(value) if use_repr else value, spec))}
            for value, spec, use_repr in FORMATS
        ],
        "float_formats": [
            {"value": value, "spec": spec, "repr": use_repr,
             **outcome(lambda: format(repr(value) if use_repr else value, spec))}
            for value, spec, use_repr in FLOAT_FORMATS
        ],
    }


def main():
    text = json.dumps(answers(), indent=1, ensure_ascii=False) + "\n"
    if "--check" in sys.argv:
        old = json.loads(OUT.read_text())
        new = json.loads(text)
        old.pop("python"), new.pop("python")
        if old != new:
            sys.exit(f"{OUT} is out of date: run python3 tools/python-oracle.py")
        print("python oracle up to date")
        return
    OUT.write_text(text)
    print(f"wrote {len(CASES) + len(FORMATS) + len(FLOAT_FORMATS)} answers to {OUT}")


if __name__ == "__main__":
    main()
