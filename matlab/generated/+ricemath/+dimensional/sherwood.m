function varargout = sherwood(varargin)
% SHERWOOD Call the C sherwood function.
% Usage: out = ricemath.dimensional.sherwood(hm, l, d)
% Inputs: coherent SI units for physical values; exact structs use C field names.
% Output: numeric, text or struct; caller buffers are columns in C row order.
% Errors: ricemath:dimensional:<kind>, with C field and reason.
% Copyright (c) 2026 Kevin J. Rice
    [varargout{1:nargout}] = ricemath_dimensional_call('sherwood', varargin{:});
end
