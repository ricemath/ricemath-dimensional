function varargout = peclet(varargin)
% PECLET Call the C peclet function.
% Usage: out = ricemath.dimensional.peclet(v, l, alpha)
% Inputs: coherent SI units for physical values; exact structs use C field names.
% Output: numeric, text or struct; caller buffers are columns in C row order.
% Errors: ricemath:dimensional:<kind>, with C field and reason.
% Copyright (c) 2026 Kevin J. Rice
    [varargout{1:nargout}] = ricemath_dimensional_call('peclet', varargin{:});
end
