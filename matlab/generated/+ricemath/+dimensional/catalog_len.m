function varargout = catalog_len(varargin)
% CATALOG_LEN Return the number of entries in the C catalog.
% Usage: count = ricemath.dimensional.catalog_len(); no inputs.
% Output: uint64 scalar; the optional second output is empty.
% Copyright (c) 2026 Kevin J. Rice
    [varargout{1:nargout}] = ricemath_dimensional_call('catalog_len', varargin{:});
end
