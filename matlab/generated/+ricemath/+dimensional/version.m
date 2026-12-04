function [out, err] = version()
% VERSION Return the C library version.
% Usage: out = ricemath.dimensional.version(); no inputs or errors.
% Output: version string.
% Copyright (c) 2026 Kevin J. Rice
    [out, err] = ricemath_dimensional_mex('version');
end
