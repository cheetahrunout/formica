"""Thermal gate alone, no ants: onset amb<10, wake amb>=? (v1.1 onset 9.84, interval by year)."""
from math import acos,pi
for Y in (200,250,300,365,450,550):
    # time per year with ambient >= 10
    up=Y*(2*acos((10-16)/9))/(2*pi); up14=Y*(acos((10-16)/9)+acos((14-16)/9))/(2*pi);up12=Y*(acos((10-16)/9)+acos((12-16)/9))/(2*pi)
    print(Y,"days amb>=10:",round(up),"; wake at 12, stop at 10:",round(up12),"; wake at 14:",round(up14))
